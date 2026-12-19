use heapless::Vec;

use crate::dict_v18::{DIC, NgAction};
use crate::edit_mode::{OutputBuf, exec_action, push_ascii, push_tap};
use crate::keycode::{B_C, B_COMM, B_D, B_F, B_J, B_K, B_M, B_SHFT, B_V, HidKey, NgKey, OsMode};

const NG_MAX_KEYS: usize = 3;

/// Continuous shift candidates (2-key shifts have priority over 1-key shifts).
const RENZOKU_SHIFTS: &[(&[NgKey], u32)] = &[
    (&[NgKey::D, NgKey::F], B_D | B_F),
    (&[NgKey::C, NgKey::V], B_C | B_V),
    (&[NgKey::J, NgKey::K], B_J | B_K),
    (&[NgKey::M, NgKey::Comm], B_M | B_COMM),
    (&[NgKey::Sft], B_SHFT),
    (&[NgKey::F], B_F),
    (&[NgKey::V], B_V),
    (&[NgKey::J], B_J),
    (&[NgKey::M], B_M),
];

#[derive(Debug, Clone, Copy)]
pub struct NaginataConfig {
    pub os_mode: OsMode,
    /// Minimum overlap duration (ms) to treat a 2-key chord as simultaneous. 0 disables separation.
    pub min_overlap_ms: u32,
    /// Delay (ms) between Unicode input steps.
    pub unicode_delay_ms: u16,
    /// Watchdog idle reset timeout (ms). 0 disables.
    pub idle_reset_ms: u32,
}

impl Default for NaginataConfig {
    fn default() -> Self {
        Self {
            os_mode: OsMode::Mac,
            min_overlap_ms: 50,
            unicode_delay_ms: 5,
            idle_reset_ms: 5000,
        }
    }
}

pub struct NaginataEngine {
    config: NaginataConfig,
    is_naginata: bool,
    pressed_keys: u32,
    pending: Vec<NgKey, NG_MAX_KEYS>,
    last_press_time: u64,
    last_activity_time: u64,
    last_pressed_key: Option<NgKey>,
    defer_flush: bool,
    last_was_renzoku: bool,
}

impl NaginataEngine {
    pub const fn new(config: NaginataConfig) -> Self {
        Self {
            config,
            is_naginata: false,
            pressed_keys: 0,
            pending: Vec::new(),
            last_press_time: 0,
            last_activity_time: 0,
            last_pressed_key: None,
            defer_flush: false,
            last_was_renzoku: false,
        }
    }

    pub const fn is_naginata(&self) -> bool {
        self.is_naginata
    }

    pub const fn os_mode(&self) -> OsMode {
        self.config.os_mode
    }

    pub fn switch_os(&mut self, os: OsMode) {
        self.config.os_mode = os;
    }

    pub fn show_os(&self) -> OutputBuf {
        let mut out = OutputBuf::new();
        match self.config.os_mode {
            OsMode::Win => push_ascii(&mut out, "win"),
            OsMode::Mac => push_ascii(&mut out, "mac"),
            OsMode::Linux => push_ascii(&mut out, "linux"),
        }
        out
    }

    pub fn clear(&mut self) {
        self.pending.clear();
        self.pressed_keys = 0;
        self.last_press_time = 0;
        self.last_pressed_key = None;
        self.defer_flush = false;
        self.last_was_renzoku = false;
    }

    pub fn naginata_on(&mut self) -> OutputBuf {
        self.is_naginata = true;
        self.clear();
        let mut out = OutputBuf::new();
        exec_action(
            &mut out,
            self.config.os_mode,
            self.config.unicode_delay_ms,
            NgAction::NgOn,
        );
        out
    }

    pub fn naginata_off(&mut self) -> OutputBuf {
        self.is_naginata = false;
        self.clear();
        let mut out = OutputBuf::new();
        exec_action(
            &mut out,
            self.config.os_mode,
            self.config.unicode_delay_ms,
            NgAction::NgOff,
        );
        out
    }

    /// Next timer deadline (in ms) when `tick()` should be called.
    pub fn next_deadline_ms(&self) -> Option<u64> {
        let mut deadline: Option<u64> = None;

        if self.defer_flush && self.config.min_overlap_ms > 0 {
            let d = self.last_press_time.saturating_add(self.config.min_overlap_ms as u64);
            deadline = Some(d);
        }

        if self.config.idle_reset_ms > 0 && (self.pressed_keys != 0 || !self.pending.is_empty()) {
            let d = self
                .last_activity_time
                .saturating_add(self.config.idle_reset_ms as u64);
            deadline = Some(match deadline {
                Some(cur) => cur.min(d),
                None => d,
            });
        }

        deadline
    }

    pub fn press_key(&mut self, key: NgKey, now_ms: u64) -> OutputBuf {
        self.last_activity_time = now_ms;
        let mut out = OutputBuf::new();
        self.pressed_keys |= key.bit();

        if key.is_shift() {
            self.flush_pending(&mut out);
            self.pending.clear();
            let _ = self.pending.push(key);
        } else {
            self.last_pressed_key = Some(key);
            self.last_press_time = now_ms;

            let can_combine = if !self.pending.is_empty()
                && self.pending.len() < NG_MAX_KEYS
                && *self.pending.last().unwrap() != key
            {
                let mut cand: Vec<NgKey, NG_MAX_KEYS> = self.pending.clone();
                let _ = cand.push(key);
                count_kana_entries(&cand, false) > 0
            } else {
                false
            };

            if can_combine {
                let _ = self.pending.push(key);
            } else {
                self.flush_pending(&mut out);
                self.pending.clear();
                let _ = self.pending.push(key);
            }
        }

        let renzoku = self.try_renzoku_shift(key);
        self.last_was_renzoku = renzoku;

        if count_kana_entries(&self.pending, false) == 1 {
            let n_moji = self.pending.iter().filter(|k| !k.is_shift()).count();
            if self.config.min_overlap_ms > 0 && n_moji == 2 && !renzoku {
                self.defer_flush = true;
            } else {
                self.flush_pending(&mut out);
            }
        }

        out
    }

    pub fn release_key(&mut self, key: NgKey, now_ms: u64) -> OutputBuf {
        self.last_activity_time = now_ms;
        let mut out = OutputBuf::new();

        if self.config.min_overlap_ms > 0
            && self.pending.len() == 2
            && !self.last_was_renzoku
            && !key.is_shift()
            && self.last_pressed_key != Some(key)
            && Some(self.pending[1]) == self.last_pressed_key
            && self.pending.contains(&key)
            && now_ms.saturating_sub(self.last_press_time) < self.config.min_overlap_ms as u64
        {
            let first = self.pending[0];
            let second = self.last_pressed_key.unwrap();
            self.pending.clear();
            let _ = self.pending.push(second);
            self.defer_flush = false;
            self.ng_type(&mut out, &[first]);
        }

        self.pressed_keys &= !key.bit();

        if self.pressed_keys == 0 {
            self.flush_pending(&mut out);
        } else if !self.pending.is_empty()
            && (!self.defer_flush || self.pending.contains(&key))
            && count_kana_entries(&self.pending, false) == 1
        {
            self.flush_pending(&mut out);
        }

        out
    }

    /// Periodic / deadline tick handler for deferred flush and idle watchdog.
    pub fn tick(&mut self, now_ms: u64, any_physical_key_held: bool) -> OutputBuf {
        let mut out = OutputBuf::new();

        if self.defer_flush
            && now_ms.saturating_sub(self.last_press_time) >= self.config.min_overlap_ms as u64
        {
            self.defer_flush = false;
            if !self.pending.is_empty() && count_kana_entries(&self.pending, false) == 1 {
                self.flush_pending(&mut out);
            }
        }

        if self.config.idle_reset_ms > 0
            && (self.pressed_keys != 0 || !self.pending.is_empty())
            && !any_physical_key_held
            && now_ms.saturating_sub(self.last_activity_time) >= self.config.idle_reset_ms as u64
        {
            if !self.pending.is_empty() {
                self.flush_pending(&mut out);
            }
            self.clear();
        }

        out
    }

    fn flush_pending(&mut self, out: &mut OutputBuf) {
        if self.pending.is_empty() {
            return;
        }
        let chord = self.pending.clone();
        self.pending.clear();
        self.defer_flush = false;
        self.ng_type(out, &chord);
    }

    fn try_renzoku_shift(&mut self, key: NgKey) -> bool {
        let mut current = 0u32;
        for &k in &self.pending {
            current |= k.bit();
        }

        for &(rs_keys, mask) in RENZOKU_SHIFTS {
            if (self.pressed_keys & mask) != mask || (current & mask) == mask {
                continue;
            }
            if rs_keys.contains(&key) || rs_keys.len() + self.pending.len() > NG_MAX_KEYS {
                continue;
            }
            let mut cand: Vec<NgKey, NG_MAX_KEYS> = Vec::new();
            for &rk in rs_keys {
                let _ = cand.push(rk);
            }
            for &pk in &self.pending {
                let _ = cand.push(pk);
            }
            if count_kana_entries(&cand, true) > 0 {
                self.pending = cand;
                return true;
            }
        }
        false
    }

    fn ng_type(&mut self, out: &mut OutputBuf, chord: &[NgKey]) {
        if chord.is_empty() {
            return;
        }
        if chord.len() == 1 && chord[0] == NgKey::Sft2 {
            push_tap(out, HidKey::Enter);
            return;
        }

        let mut keyset = 0u32;
        for &k in chord {
            keyset |= k.bit();
        }

        for entry in DIC {
            if (entry.shift.mask() | entry.douji) == keyset {
                match entry.action {
                    NgAction::NgOn => {
                        self.is_naginata = true;
                        self.clear();
                    }
                    NgAction::NgOff => {
                        self.is_naginata = false;
                        self.clear();
                    }
                    _ => {}
                }
                exec_action(
                    out,
                    self.config.os_mode,
                    self.config.unicode_delay_ms,
                    entry.action,
                );
                return;
            }
        }

        if chord.len() <= 1 {
            return;
        }
        self.ng_type(out, &chord[..chord.len() - 1]);
        self.ng_type(out, &chord[chord.len() - 1..]);
    }
}

fn count_kana_entries(chord: &[NgKey], exact_match: bool) -> usize {
    let n = chord.len();
    if n == 0 || n > NG_MAX_KEYS {
        return 0;
    }

    let k0 = chord[0].bit();
    let k1 = if n >= 2 { chord[1].bit() } else { 0 };
    let k2 = if n >= 3 { chord[2].bit() } else { 0 };
    let all_bits = k0 | k1 | k2;

    let mut count = 0usize;
    for entry in DIC {
        let smask = entry.shift.mask();
        let slen = entry.shift.len();
        let (prefix, rest) = match slen {
            0 => (0, all_bits),
            1 => (k0, k1 | k2),
            _ => (k0 | k1, k2),
        };

        if exact_match {
            if prefix == smask && rest == entry.douji {
                count += 1;
                if count > 1 {
                    return count;
                }
            }
        } else if (prefix & !smask) == 0 && (rest & !entry.douji) == 0 {
            if all_bits != (smask | entry.douji) {
                return 2;
            }
            count += 1;
            if count > 1 {
                return count;
            }
        }
    }
    count
}
