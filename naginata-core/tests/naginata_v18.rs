use naginata_core::dict_v18::DIC;
use naginata_core::{HidKey, NaginataConfig, NaginataEngine, NgKey, OsMode, OutputBuf, OutputOp};

fn hid_to_char(k: HidKey) -> Option<char> {
    Some(match k {
        HidKey::A => 'a',
        HidKey::B => 'b',
        HidKey::C => 'c',
        HidKey::D => 'd',
        HidKey::E => 'e',
        HidKey::F => 'f',
        HidKey::G => 'g',
        HidKey::H => 'h',
        HidKey::I => 'i',
        HidKey::J => 'j',
        HidKey::K => 'k',
        HidKey::L => 'l',
        HidKey::M => 'm',
        HidKey::N => 'n',
        HidKey::O => 'o',
        HidKey::P => 'p',
        HidKey::Q => 'q',
        HidKey::R => 'r',
        HidKey::S => 's',
        HidKey::T => 't',
        HidKey::U => 'u',
        HidKey::V => 'v',
        HidKey::W => 'w',
        HidKey::X => 'x',
        HidKey::Y => 'y',
        HidKey::Z => 'z',
        HidKey::Kc0 => '0',
        HidKey::Kc1 => '1',
        HidKey::Kc2 => '2',
        HidKey::Kc3 => '3',
        HidKey::Kc4 => '4',
        HidKey::Kc5 => '5',
        HidKey::Kc6 => '6',
        HidKey::Kc7 => '7',
        HidKey::Kc8 => '8',
        HidKey::Kc9 => '9',
        HidKey::Minus => '-',
        HidKey::Comma => ',',
        HidKey::Dot => '.',
        HidKey::Space => ' ',
        _ => return None,
    })
}

fn ops_to_string(ops: &[OutputOp]) -> String {
    let mut s = String::new();
    for op in ops {
        if let OutputOp::Press(k) = *op {
            if let Some(c) = hid_to_char(k) {
                s.push(c);
            }
        }
    }
    s
}

fn pressed_keys(ops: &[OutputOp]) -> Vec<HidKey> {
    ops.iter()
        .filter_map(|op| match *op {
            OutputOp::Press(k) => Some(k),
            _ => None,
        })
        .collect()
}

fn chord(eng: &mut NaginataEngine, now: &mut u64, keys: &[NgKey], hold_ms: u64) -> Vec<OutputOp> {
    let mut all = Vec::new();
    for (i, &k) in keys.iter().enumerate() {
        *now += if i == 0 { 10 } else { 5 };
        all.extend(eng.press_key(k, *now));
    }
    *now += hold_ms;
    all.extend(eng.tick(*now, true));
    for &k in keys {
        *now += 5;
        all.extend(eng.release_key(k, *now));
    }
    all
}

fn tap(eng: &mut NaginataEngine, now: &mut u64, key: NgKey) -> Vec<OutputOp> {
    let mut all = Vec::new();
    *now += 10;
    all.extend(eng.press_key(key, *now));
    *now += 10;
    all.extend(eng.release_key(key, *now));
    all
}

fn collect(buf: OutputBuf) -> Vec<OutputOp> {
    buf.into_iter().collect()
}

#[test]
fn dictionary_entry_count() {
    assert_eq!(DIC.len(), 232);
}

#[test]
fn on_off_and_os_switch() {
    let mut eng = NaginataEngine::new(NaginataConfig::default());
    assert!(!eng.is_naginata());
    assert_eq!(eng.os_mode(), OsMode::Mac);

    let on_mac = collect(eng.naginata_on());
    assert!(eng.is_naginata());
    assert_eq!(
        on_mac,
        vec![
            OutputOp::NaginataOn,
            OutputOp::Press(HidKey::Lang1),
            OutputOp::Release(HidKey::Lang1),
        ]
    );

    let off_mac = collect(eng.naginata_off());
    assert!(!eng.is_naginata());
    assert_eq!(
        off_mac,
        vec![
            OutputOp::NaginataOff,
            OutputOp::Press(HidKey::Lang2),
            OutputOp::Release(HidKey::Lang2),
        ]
    );

    eng.switch_os(OsMode::Win);
    assert_eq!(ops_to_string(&collect(eng.show_os())), "win");
    assert_eq!(pressed_keys(&collect(eng.naginata_on())), vec![HidKey::Int4]);
    assert_eq!(pressed_keys(&collect(eng.naginata_off())), vec![HidKey::Int5]);

    eng.switch_os(OsMode::Linux);
    assert_eq!(ops_to_string(&collect(eng.show_os())), "linux");
}

#[test]
fn v18_tanda_and_center_shift() {
    let mut eng = NaginataEngine::new(NaginataConfig::default());
    let mut now = 0u64;
    eng.naginata_on();

    // Q has no single-tap output in v18
    assert!(tap(&mut eng, &mut now, NgKey::Q).is_empty());

    // Basic single taps
    assert_eq!(ops_to_string(&tap(&mut eng, &mut now, NgKey::W)), "ki");
    assert_eq!(ops_to_string(&tap(&mut eng, &mut now, NgKey::J)), "a");
    assert_eq!(ops_to_string(&tap(&mut eng, &mut now, NgKey::K)), "i");
    assert_eq!(ops_to_string(&tap(&mut eng, &mut now, NgKey::L)), "u");
    assert_eq!(ops_to_string(&tap(&mut eng, &mut now, NgKey::Sft)), " ");
    assert_eq!(
        pressed_keys(&tap(&mut eng, &mut now, NgKey::Sft2)),
        vec![HidKey::Enter]
    );

    // v18 center-shift changes: W=ね, R=め, S=み, B=ぬ
    assert_eq!(
        ops_to_string(&chord(&mut eng, &mut now, &[NgKey::Sft, NgKey::W], 60)),
        "ne"
    );
    assert_eq!(
        ops_to_string(&chord(&mut eng, &mut now, &[NgKey::Sft, NgKey::R], 60)),
        "me"
    );
    assert_eq!(
        ops_to_string(&chord(&mut eng, &mut now, &[NgKey::Sft, NgKey::S], 60)),
        "mi"
    );
    assert_eq!(
        ops_to_string(&chord(&mut eng, &mut now, &[NgKey::Sft, NgKey::B], 60)),
        "nu"
    );
    assert_eq!(
        ops_to_string(&chord(&mut eng, &mut now, &[NgKey::Sft2, NgKey::W], 60)),
        "ne"
    );
}

#[test]
fn dakuon_handakuon_youon() {
    let mut eng = NaginataEngine::new(NaginataConfig::default());
    let mut now = 0u64;
    eng.naginata_on();

    // J + F -> ga
    assert_eq!(
        ops_to_string(&chord(&mut eng, &mut now, &[NgKey::J, NgKey::F], 60)),
        "ga"
    );
    // F + U -> za
    assert_eq!(
        ops_to_string(&chord(&mut eng, &mut now, &[NgKey::F, NgKey::U], 60)),
        "za"
    );
    // M + C -> pa
    assert_eq!(
        ops_to_string(&chord(&mut eng, &mut now, &[NgKey::M, NgKey::C], 60)),
        "pa"
    );
    // H + R -> sya
    assert_eq!(
        ops_to_string(&chord(&mut eng, &mut now, &[NgKey::H, NgKey::R], 60)),
        "sya"
    );
    // J + H + R -> zya (3-key chord)
    assert_eq!(
        ops_to_string(&chord(&mut eng, &mut now, &[NgKey::J, NgKey::H, NgKey::R], 60)),
        "zya"
    );
}

#[test]
fn min_overlap_rollover_separation() {
    let mut eng = NaginataEngine::new(NaginataConfig::default());
    eng.naginata_on();

    // J (a) and F (ka) can combine into "ga" (J+F).
    // If J is released within min_overlap_ms (50ms) after F is pressed,
    // it should separate into "a" + "ka" instead of "ga".
    let mut all = Vec::new();
    all.extend(eng.press_key(NgKey::J, 100));
    all.extend(eng.press_key(NgKey::F, 120));
    all.extend(eng.release_key(NgKey::J, 140)); // overlap = 20ms < 50ms
    all.extend(eng.release_key(NgKey::F, 180));
    assert_eq!(ops_to_string(&all), "aka");

    // If overlap >= 50ms, it becomes "ga".
    let mut all2 = Vec::new();
    all2.extend(eng.press_key(NgKey::J, 300));
    all2.extend(eng.press_key(NgKey::F, 310));
    all2.extend(eng.tick(360, true)); // 50ms elapsed -> deferred flush fires "ga"
    all2.extend(eng.release_key(NgKey::J, 380));
    all2.extend(eng.release_key(NgKey::F, 390));
    assert_eq!(ops_to_string(&all2), "ga");
}

#[test]
fn renzoku_shift_works() {
    let mut eng = NaginataEngine::new(NaginataConfig::default());
    eng.naginata_on();

    // Hold Sft, tap W ("ne"), then tap R ("me") while still holding Sft
    let mut all = Vec::new();
    all.extend(eng.press_key(NgKey::Sft, 10));
    all.extend(eng.press_key(NgKey::W, 20));
    all.extend(eng.release_key(NgKey::W, 40));
    all.extend(eng.press_key(NgKey::R, 60));
    all.extend(eng.release_key(NgKey::R, 80));
    all.extend(eng.release_key(NgKey::Sft, 100));
    assert_eq!(ops_to_string(&all), "neme");
}

#[test]
fn edit_mode_os_shortcuts_and_unicode() {
    let mut eng = NaginataEngine::new(NaginataConfig {
        os_mode: OsMode::Mac,
        ..Default::default()
    });
    let mut now = 0u64;
    eng.naginata_on();

    // D+F + Y -> Home (Mac: Ctrl+A)
    let mac_home = chord(&mut eng, &mut now, &[NgKey::D, NgKey::F, NgKey::Y], 60);
    assert_eq!(pressed_keys(&mac_home), vec![HidKey::LCtrl, HidKey::A]);

    // Switch to Win -> D+F + Y -> Home
    eng.switch_os(OsMode::Win);
    let win_home = chord(&mut eng, &mut now, &[NgKey::D, NgKey::F, NgKey::Y], 60);
    assert_eq!(pressed_keys(&win_home), vec![HidKey::Home]);

    // C+V + H -> Copy (Win: Ctrl+C, Mac: Gui+C)
    let win_copy = chord(&mut eng, &mut now, &[NgKey::C, NgKey::V, NgKey::H], 60);
    assert_eq!(pressed_keys(&win_copy), vec![HidKey::LCtrl, HidKey::C]);
    eng.switch_os(OsMode::Mac);
    let mac_copy = chord(&mut eng, &mut now, &[NgKey::C, NgKey::V, NgKey::H], 60);
    assert_eq!(pressed_keys(&mac_copy), vec![HidKey::LGui, HidKey::C]);

    // J+K + F -> 「 (U+300C) on Mac: LAlt + 300c
    let mac_kakko = chord(&mut eng, &mut now, &[NgKey::J, NgKey::K, NgKey::F], 60);
    assert_eq!(ops_to_string(&mac_kakko), "300c");
    assert!(mac_kakko.contains(&OutputOp::Press(HidKey::LAlt)));
    assert!(mac_kakko.contains(&OutputOp::Release(HidKey::LAlt)));

    // Switch to Linux -> J+K + F -> INT5 + Ctrl+Shift+U + 300c + Enter + INT4
    eng.switch_os(OsMode::Linux);
    let lnx_kakko = chord(&mut eng, &mut now, &[NgKey::J, NgKey::K, NgKey::F], 60);
    assert!(lnx_kakko.contains(&OutputOp::Press(HidKey::Int5)));
    assert!(lnx_kakko.contains(&OutputOp::Press(HidKey::Int4)));
    assert_eq!(ops_to_string(&lnx_kakko), "u300c");
}

#[test]
fn in_layer_ng_off_chord() {
    let mut eng = NaginataEngine::new(NaginataConfig::default());
    let mut now = 0u64;
    eng.naginata_on();
    assert!(eng.is_naginata());

    // F + G -> NG_OFF
    let ops = chord(&mut eng, &mut now, &[NgKey::F, NgKey::G], 60);
    assert!(!eng.is_naginata());
    assert!(ops.contains(&OutputOp::NaginataOff));
    assert!(ops.contains(&OutputOp::Press(HidKey::Lang2)));
}

#[test]
fn os_mode_u8_roundtrip() {
    for mode in [OsMode::Win, OsMode::Mac, OsMode::Linux] {
        assert_eq!(OsMode::from_u8(mode.to_u8()), Some(mode));
    }
    assert_eq!(OsMode::from_u8(3), None);
    assert_eq!(OsMode::from_u8(0xFF), None);
}
