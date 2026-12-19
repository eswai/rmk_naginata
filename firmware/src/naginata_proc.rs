use defmt::{info, warn};
use embassy_futures::select::{Either3, select3};
use embassy_time::{Duration, Instant, Timer};
use naginata_core::{HidKey, NaginataConfig, NaginataEngine, NgKey, OsMode, OutputBuf, OutputOp};
use rmk::channel::USB_REPORT_CHANNEL;
use rmk::event::{ActionEvent, KeyboardEvent, ModifierEvent, SubscribableEvent, publish_event_async};
use rmk::hid::{KeyboardReport, Report};
use rmk::storage::{read_user_data, store_user_data};
use rmk::types::action::Action;

use crate::keymap::{NGOFF_KEY_COL, NGOFF_KEY_ROW, USER_NG_SHOS, USER_NGSW_LNX, USER_NGSW_MAC, USER_NGSW_WIN};

/// RMK user-data storage slot used to persist the selected `OsMode`.
const USER_DATA_SLOT_OS_MODE: u8 = 0;

/// Inter-key delay (ms) between HID press/release reports to ensure host OS
/// processes rapid kana/edit sequences reliably without dropping or reordering keys.
const KEY_DELAY_MS: u64 = 2;

/// Modifier mask for Ctrl, Alt, Gui (both left and right).
/// When any of these is held, Naginata keys pass through as regular QWERTY shortcuts.
const SHORTCUT_MOD_MASK: u8 = 0b1101_1101;

pub struct NaginataProcessor {
    engine: NaginataEngine,
    /// Modifier bitmask currently held on the physical keyboard (from RMK's ModifierEvent).
    host_mods: u8,
    /// Modifier bitmask currently pressed by Naginata output operations.
    out_mods: u8,
    /// Currently pressed non-modifier HID keycodes driven by Naginata output.
    out_keys: [u8; 6],
    /// Count of currently held Naginata keys (used for watchdog).
    held_ng_keys: u8,
}

impl NaginataProcessor {
    pub const fn new(os_mode: OsMode) -> Self {
        Self {
            engine: NaginataEngine::new(NaginataConfig {
                os_mode,
                min_overlap_ms: 50,
                unicode_delay_ms: 5,
                idle_reset_ms: 5000,
            }),
            host_mods: 0,
            out_mods: 0,
            out_keys: [0; 6],
            held_ng_keys: 0,
        }
    }

    pub async fn run(&mut self) -> ! {
        let mut action_sub = ActionEvent::subscriber();
        let mut mod_sub = ModifierEvent::subscriber();

        if let Some(data) = read_user_data(USER_DATA_SLOT_OS_MODE).await
            && let Some(&raw) = data.first()
            && let Some(os_mode) = OsMode::from_u8(raw)
        {
            info!("Restored Naginata OS -> {}", os_mode_name(os_mode));
            self.engine.switch_os(os_mode);
        }

        loop {
            let deadline = self.engine.next_deadline_ms();
            let timer_fut = async {
                match deadline {
                    Some(ms) => Timer::at(Instant::from_millis(ms)).await,
                    None => core::future::pending::<()>().await,
                }
            };

            match select3(action_sub.next_message_pure(), mod_sub.next_message_pure(), timer_fut).await {
                Either3::First(ev) => self.handle_action_event(ev).await,
                Either3::Second(ev) => {
                    self.host_mods = ev.modifier.into_bits();
                }
                Either3::Third(()) => {
                    let now_ms = Instant::now().as_millis();
                    let ops = self.engine.tick(now_ms, self.held_ng_keys > 0);
                    self.execute_ops(&ops, true).await;
                }
            }
        }
    }

    async fn handle_action_event(&mut self, ev: ActionEvent) {
        let pressed = ev.keyboard_event.pressed;
        let now_ms = Instant::now().as_millis();

        match ev.action {
            // DefaultLayer(1) = NGON (from dedicated key or H+J combo)
            Action::DefaultLayer(1) => {
                if !pressed && !self.engine.is_naginata() {
                    info!("Naginata ON");
                    let ops = self.engine.naginata_on();
                    self.execute_ops(&ops, false).await;
                }
            }
            // DefaultLayer(0) = NGOFF (from dedicated key, F+G combo, or in-layer F+G)
            Action::DefaultLayer(0) => {
                if !pressed && self.engine.is_naginata() {
                    info!("Naginata OFF");
                    let ops = self.engine.naginata_off();
                    self.execute_ops(&ops, false).await;
                }
            }
            Action::User(id) => match id {
                USER_NGSW_WIN => {
                    if pressed {
                        self.switch_and_persist_os(OsMode::Win).await;
                    }
                }
                USER_NGSW_MAC => {
                    if pressed {
                        self.switch_and_persist_os(OsMode::Mac).await;
                    }
                }
                USER_NGSW_LNX => {
                    if pressed {
                        self.switch_and_persist_os(OsMode::Linux).await;
                    }
                }
                USER_NG_SHOS => {
                    if pressed {
                        let ops = self.engine.show_os();
                        self.execute_ops(&ops, false).await;
                    }
                }
                _ => {
                    if let Some(ng_key) = NgKey::from_u8(id) {
                        self.handle_ng_key(ng_key, pressed, now_ms).await;
                    }
                }
            },
            _ => {}
        }
    }

    async fn switch_and_persist_os(&mut self, os_mode: OsMode) {
        info!("Naginata OS -> {}", os_mode_name(os_mode));
        self.engine.switch_os(os_mode);
        if store_user_data(USER_DATA_SLOT_OS_MODE, &[os_mode.to_u8()])
            .await
            .is_err()
        {
            warn!("Failed to persist Naginata OS mode");
        }
    }

    async fn handle_ng_key(&mut self, key: NgKey, pressed: bool, now_ms: u64) {
        if pressed {
            self.held_ng_keys = self.held_ng_keys.saturating_add(1);
        } else {
            self.held_ng_keys = self.held_ng_keys.saturating_sub(1);
        }

        // If Ctrl / Alt / Gui is held, pass through as the underlying QWERTY key
        // so OS shortcuts (Cmd+C, Ctrl+S, etc.) work seamlessly in Naginata mode.
        if (self.host_mods & SHORTCUT_MOD_MASK) != 0 {
            let hid = key.passthrough_hid();
            if pressed {
                self.send_key_press(hid).await;
            } else {
                self.send_key_release(hid).await;
            }
            return;
        }

        let ops = if pressed {
            self.engine.press_key(key, now_ms)
        } else {
            self.engine.release_key(key, now_ms)
        };
        self.execute_ops(&ops, true).await;
    }

    async fn execute_ops(&mut self, ops: &OutputBuf, emit_layer_switch: bool) {
        for &op in ops {
            match op {
                OutputOp::Press(hid) => {
                    self.send_key_press(hid).await;
                    Timer::after(Duration::from_millis(KEY_DELAY_MS)).await;
                }
                OutputOp::Release(hid) => {
                    self.send_key_release(hid).await;
                    Timer::after(Duration::from_millis(KEY_DELAY_MS)).await;
                }
                OutputOp::Delay(ms) => {
                    Timer::after(Duration::from_millis(ms as u64)).await;
                }
                OutputOp::NaginataOn => {
                    // Layer 1 is already active when triggered from DefaultLayer(1) or in-layer H+J.
                }
                OutputOp::NaginataOff => {
                    if emit_layer_switch {
                        // Trigger RMK's NGOFF key (DefaultLayer(0)) to switch back to Layer 0.
                        publish_event_async(KeyboardEvent::key(NGOFF_KEY_ROW, NGOFF_KEY_COL, true)).await;
                        publish_event_async(KeyboardEvent::key(NGOFF_KEY_ROW, NGOFF_KEY_COL, false)).await;
                    }
                }
            }
        }
    }

    async fn send_key_press(&mut self, hid: HidKey) {
        if let Some(mbit) = hid.modifier_bit() {
            self.out_mods |= mbit;
        } else {
            let code = hid as u8;
            if !self.out_keys.contains(&code) {
                for slot in &mut self.out_keys {
                    if *slot == 0 {
                        *slot = code;
                        break;
                    }
                }
            }
        }
        self.flush_report().await;
    }

    async fn send_key_release(&mut self, hid: HidKey) {
        if let Some(mbit) = hid.modifier_bit() {
            self.out_mods &= !mbit;
        } else {
            let code = hid as u8;
            for slot in &mut self.out_keys {
                if *slot == code {
                    *slot = 0;
                }
            }
        }
        self.flush_report().await;
    }

    async fn flush_report(&self) {
        let report = KeyboardReport {
            modifier: self.host_mods | self.out_mods,
            reserved: 0,
            leds: 0,
            keycodes: self.out_keys,
        };
        USB_REPORT_CHANNEL.send(Report::KeyboardReport(report)).await;
    }
}

const fn os_mode_name(os_mode: OsMode) -> &'static str {
    match os_mode {
        OsMode::Win => "Win",
        OsMode::Mac => "Mac",
        OsMode::Linux => "Linux",
    }
}
