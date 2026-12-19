use naginata_core::NgKey;
use rmk::types::action::{Action, KeyAction, KeyboardAction};
use rmk::types::keycode::HidKeyCode;
use rmk::types::modifier::ModifierCombination;
use rmk::{a, df, k, layer, mo};

pub const ROW: usize = 4;
pub const COL: usize = 10;
pub const NUM_LAYER: usize = 5;

// User action IDs (0..=31 map directly to NgKey::from_u8)
pub const USER_NGSW_WIN: u8 = 32;
pub const USER_NGSW_MAC: u8 = 33;
pub const USER_NGSW_LNX: u8 = 34;
pub const USER_NG_SHOS: u8 = 35;

/// Matrix coordinates of the dedicated NGOFF key (row 3, col 9),
/// used to trigger RMK's `DefaultLayer(0)` when in-layer F+G turns Naginata off.
pub const NGOFF_KEY_ROW: u8 = 3;
pub const NGOFF_KEY_COL: u8 = 9;

const fn ng(key: NgKey) -> KeyAction {
    KeyAction::Single(Action::User(key as u8))
}

const fn user(id: u8) -> KeyAction {
    KeyAction::Single(Action::User(id))
}

/// Shifted HID key helper (e.g. `:`, `"`, `(`, `{`, `!`, `?`, etc.).
const fn sk(key: HidKeyCode) -> KeyAction {
    KeyAction::Single(Action::KeyWithModifier(key, ModifierCombination::LSHIFT))
}

const BOOTLOADER: KeyAction = KeyAction::Single(Action::KeyboardControl(KeyboardAction::Bootloader));

const LOWER: KeyAction = mo!(2);
const RAISE: KeyAction = mo!(3);
const NGON: KeyAction = df!(1);
const NGOFF: KeyAction = df!(0);

#[rustfmt::skip]
pub const fn get_default_keymap() -> [[[KeyAction; COL]; ROW]; NUM_LAYER] {
    [
        // Layer 0: QWERTY
        layer!([
            [k!(Q),     k!(W),      k!(E),     k!(R),     k!(T),     k!(Y),     k!(U),     k!(I),     k!(O),     k!(P)],
            [k!(A),     k!(S),      k!(D),     k!(F),     k!(G),     k!(H),     k!(J),     k!(K),     k!(L),     k!(Semicolon)],
            [k!(Z),     k!(X),      k!(C),     k!(V),     k!(B),     k!(N),     k!(M),     k!(Comma), k!(Dot),   k!(Slash)],
            [k!(LCtrl), k!(LShift), k!(LGui),  LOWER,     k!(Space), k!(Enter), RAISE,     k!(RCtrl), NGON,      NGOFF]
        ]),
        // Layer 1: Naginata-shiki v18
        layer!([
            [ng(NgKey::Q), ng(NgKey::W), ng(NgKey::E), ng(NgKey::R), ng(NgKey::T),    ng(NgKey::Y),    ng(NgKey::U), ng(NgKey::I),    ng(NgKey::O),   ng(NgKey::P)],
            [ng(NgKey::A), ng(NgKey::S), ng(NgKey::D), ng(NgKey::F), ng(NgKey::G),    ng(NgKey::H),    ng(NgKey::J), ng(NgKey::K),    ng(NgKey::L),   ng(NgKey::Scln)],
            [ng(NgKey::Z), ng(NgKey::X), ng(NgKey::C), ng(NgKey::V), ng(NgKey::B),    ng(NgKey::N),    ng(NgKey::M), ng(NgKey::Comm), ng(NgKey::Dot), ng(NgKey::Slsh)],
            [k!(LCtrl),    k!(LShift),   k!(LGui),     LOWER,        ng(NgKey::Sft),  ng(NgKey::Sft2), RAISE,        k!(RCtrl),       NGON,           NGOFF]
        ]),
        // Layer 2: LOWER (symbols & numbers)
        layer!([
            [k!(Tab),    sk(HidKeyCode::Semicolon),    k!(Semicolon),              sk(HidKeyCode::Quote),      k!(Quote), k!(Slash),              k!(Kc7), k!(Kc8), k!(Kc9), k!(Minus)],
            [k!(Escape), k!(LeftBracket),              sk(HidKeyCode::LeftBracket),sk(HidKeyCode::Kc9),        a!(No),    sk(HidKeyCode::Kc8),    k!(Kc4), k!(Kc5), k!(Kc6), sk(HidKeyCode::Equal)],
            [a!(No),     k!(RightBracket),             sk(HidKeyCode::RightBracket),sk(HidKeyCode::Kc0),       a!(No),    k!(Kc0),                k!(Kc1), k!(Kc2), k!(Kc3), k!(Equal)],
            [a!(Transparent), a!(Transparent), a!(Transparent), a!(Transparent), a!(Transparent), a!(Transparent), a!(Transparent), a!(Transparent), a!(Transparent), a!(Transparent)]
        ]),
        // Layer 3: RAISE (symbols & cursor)
        layer!([
            [sk(HidKeyCode::Grave), sk(HidKeyCode::Kc2),       sk(HidKeyCode::Kc3),   sk(HidKeyCode::Kc4),   a!(No),                    a!(No), k!(Home), k!(Up),   k!(End),   k!(Delete)],
            [sk(HidKeyCode::Kc6),   sk(HidKeyCode::Kc7),       sk(HidKeyCode::Slash), sk(HidKeyCode::Kc5),   k!(International3),        a!(No), k!(Left), k!(Down), k!(Right), k!(Backspace)],
            [k!(Grave),             sk(HidKeyCode::Backslash), sk(HidKeyCode::Kc1),   sk(HidKeyCode::Minus), a!(No),                    a!(No), a!(No),   a!(No),   a!(No),    a!(No)],
            [a!(Transparent), a!(Transparent), a!(Transparent), a!(Transparent), a!(Transparent), a!(Transparent), a!(Transparent), a!(Transparent), a!(Transparent), a!(Transparent)]
        ]),
        // Layer 4: ADJUST (function keys, OS switch, bootloader)
        layer!([
            [BOOTLOADER, k!(F1), k!(F2),  k!(F3),  k!(F4),  user(USER_NGSW_WIN), user(USER_NGSW_MAC), user(USER_NGSW_LNX), user(USER_NG_SHOS), a!(No)],
            [a!(No),         k!(F5), k!(F6),  k!(F7),  k!(F8),  a!(No),              a!(No),              a!(No),              a!(No),             a!(No)],
            [a!(No),         k!(F9), k!(F10), k!(F11), k!(F12), a!(No),              a!(No),              a!(No),              a!(No),             a!(No)],
            [a!(No),         a!(No), a!(No),  a!(No),  a!(No),  a!(No),              a!(No),              a!(No),              a!(No),             a!(No)]
        ]),
    ]
}
