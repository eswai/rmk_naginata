use heapless::Vec;

use crate::dict_v18::NgAction;
use crate::keycode::{HidKey, OsMode, OutputOp};

pub const MAX_OUT_OPS: usize = 256;
pub type OutputBuf = Vec<OutputOp, MAX_OUT_OPS>;

#[inline]
pub fn push_op(out: &mut OutputBuf, op: OutputOp) {
    let _ = out.push(op);
}

#[inline]
pub fn push_press(out: &mut OutputBuf, key: HidKey) {
    push_op(out, OutputOp::Press(key));
}

#[inline]
pub fn push_release(out: &mut OutputBuf, key: HidKey) {
    push_op(out, OutputOp::Release(key));
}

#[inline]
pub fn push_delay(out: &mut OutputBuf, ms: u16) {
    if ms > 0 {
        push_op(out, OutputOp::Delay(ms));
    }
}

#[inline]
pub fn push_tap(out: &mut OutputBuf, key: HidKey) {
    push_press(out, key);
    push_release(out, key);
}

pub fn push_repeat(out: &mut OutputBuf, key: HidKey, count: usize) {
    for _ in 0..count {
        push_tap(out, key);
    }
}

pub fn push_mod_tap(out: &mut OutputBuf, mods: &[HidKey], key: HidKey) {
    for &m in mods {
        push_press(out, m);
    }
    push_tap(out, key);
    for &m in mods.iter().rev() {
        push_release(out, m);
    }
}

pub fn push_shifted(out: &mut OutputBuf, key: HidKey, count: usize) {
    if count == 0 {
        return;
    }
    push_press(out, HidKey::LShift);
    for _ in 0..count {
        push_tap(out, key);
    }
    push_release(out, HidKey::LShift);
}

pub fn push_ascii(out: &mut OutputBuf, text: &str) {
    for b in text.bytes() {
        if let Some(k) = HidKey::from_ascii(b) {
            push_tap(out, k);
        }
    }
}

fn push_hex_u32(out: &mut OutputBuf, val: u32, min_digits: usize) {
    let mut buf = [0u8; 8];
    let mut len = 0usize;
    let mut v = val;
    loop {
        let digit = (v & 0xF) as u8;
        buf[len] = if digit < 10 {
            b'0' + digit
        } else {
            b'a' + (digit - 10)
        };
        len += 1;
        v >>= 4;
        if v == 0 && len >= min_digits {
            break;
        }
    }
    for i in (0..len).rev() {
        if let Some(k) = HidKey::from_ascii(buf[i]) {
            push_tap(out, k);
        }
    }
}

pub fn push_unicode(out: &mut OutputBuf, os: OsMode, unicode_delay_ms: u16, text: &str) {
    match os {
        OsMode::Linux => {
            push_tap(out, HidKey::Int5);
            for ch in text.chars() {
                push_press(out, HidKey::LCtrl);
                push_press(out, HidKey::LShift);
                push_tap(out, HidKey::U);
                push_release(out, HidKey::LShift);
                push_release(out, HidKey::LCtrl);
                push_delay(out, unicode_delay_ms);
                push_hex_u32(out, ch as u32, 1);
                push_tap(out, HidKey::Enter);
                push_delay(out, unicode_delay_ms);
            }
            push_tap(out, HidKey::Int4);
        }
        OsMode::Win => {
            for ch in text.chars() {
                push_press(out, HidKey::RAlt);
                push_tap(out, HidKey::U);
                push_release(out, HidKey::RAlt);
                push_delay(out, unicode_delay_ms);
                push_hex_u32(out, ch as u32, 1);
                push_tap(out, HidKey::Enter);
                push_delay(out, unicode_delay_ms);
            }
            push_tap(out, HidKey::Enter);
        }
        OsMode::Mac => {
            for ch in text.chars() {
                push_press(out, HidKey::LAlt);
                push_delay(out, unicode_delay_ms);
                push_hex_u32(out, ch as u32, 4);
                push_release(out, HidKey::LAlt);
                push_delay(out, unicode_delay_ms);
            }
        }
    }
}

fn push_home(out: &mut OutputBuf, os: OsMode) {
    match os {
        OsMode::Mac => push_mod_tap(out, &[HidKey::LCtrl], HidKey::A),
        OsMode::Win | OsMode::Linux => push_tap(out, HidKey::Home),
    }
}

fn push_end(out: &mut OutputBuf, os: OsMode) {
    match os {
        OsMode::Mac => push_mod_tap(out, &[HidKey::LCtrl], HidKey::E),
        OsMode::Win | OsMode::Linux => push_tap(out, HidKey::End),
    }
}

fn push_s_home(out: &mut OutputBuf, os: OsMode) {
    match os {
        OsMode::Mac => push_mod_tap(out, &[HidKey::LShift, HidKey::LCtrl], HidKey::A),
        OsMode::Win | OsMode::Linux => push_mod_tap(out, &[HidKey::LShift], HidKey::Home),
    }
}

fn push_s_end(out: &mut OutputBuf, os: OsMode) {
    match os {
        OsMode::Mac => push_mod_tap(out, &[HidKey::LShift, HidKey::LCtrl], HidKey::E),
        OsMode::Win | OsMode::Linux => push_mod_tap(out, &[HidKey::LShift], HidKey::End),
    }
}

pub fn exec_action(out: &mut OutputBuf, os: OsMode, unicode_delay_ms: u16, action: NgAction) {
    match action {
        NgAction::Kana(s) => push_ascii(out, s),
        NgAction::Unicode(s) => push_unicode(out, os, unicode_delay_ms, s),
        NgAction::NgOn => {
            push_op(out, OutputOp::NaginataOn);
            push_tap(
                out,
                if os == OsMode::Mac {
                    HidKey::Lang1
                } else {
                    HidKey::Int4
                },
            );
        }
        NgAction::NgOff => {
            push_op(out, OutputOp::NaginataOff);
            push_tap(
                out,
                if os == OsMode::Mac {
                    HidKey::Lang2
                } else {
                    HidKey::Int5
                },
            );
        }

        NgAction::Bspc => push_tap(out, HidKey::Backspace),
        NgAction::Del => push_tap(out, HidKey::Delete),
        NgAction::Ent => push_tap(out, HidKey::Enter),
        NgAction::Slsh => push_tap(out, HidKey::Slash),
        NgAction::Left => push_tap(out, HidKey::Left),
        NgAction::Right => push_tap(out, HidKey::Right),
        NgAction::Up => push_tap(out, HidKey::Up),
        NgAction::Down => push_tap(out, HidKey::Down),

        NgAction::SLeft => push_shifted(out, HidKey::Left, 1),
        NgAction::SRight => push_shifted(out, HidKey::Right, 1),
        NgAction::SUp => push_shifted(out, HidKey::Up, 1),
        NgAction::SDown => push_shifted(out, HidKey::Down, 1),
        NgAction::SLeft7 => push_shifted(out, HidKey::Left, 7),
        NgAction::SRight7 => push_shifted(out, HidKey::Right, 7),
        NgAction::SUp7 => push_shifted(out, HidKey::Up, 7),
        NgAction::SDown7 => push_shifted(out, HidKey::Down, 7),
        NgAction::SEsc3 => push_shifted(out, HidKey::Escape, 3),

        NgAction::Home => push_home(out, os),
        NgAction::End => push_end(out, os),
        NgAction::SHome => push_s_home(out, os),
        NgAction::SEnd => push_s_end(out, os),

        NgAction::Cut => match os {
            OsMode::Mac => push_mod_tap(out, &[HidKey::LGui], HidKey::X),
            OsMode::Win | OsMode::Linux => push_mod_tap(out, &[HidKey::LCtrl], HidKey::X),
        },
        NgAction::Copy => match os {
            OsMode::Mac => push_mod_tap(out, &[HidKey::LGui], HidKey::C),
            OsMode::Win | OsMode::Linux => push_mod_tap(out, &[HidKey::LCtrl], HidKey::C),
        },
        NgAction::Paste => match os {
            OsMode::Mac => {
                push_press(out, HidKey::LGui);
                push_delay(out, 100);
                push_tap(out, HidKey::V);
                push_delay(out, 100);
                push_release(out, HidKey::LGui);
                push_delay(out, 100);
            }
            OsMode::Win | OsMode::Linux => push_mod_tap(out, &[HidKey::LCtrl], HidKey::V),
        },
        NgAction::Undo => match os {
            OsMode::Mac => push_mod_tap(out, &[HidKey::LGui], HidKey::Z),
            OsMode::Win | OsMode::Linux => push_mod_tap(out, &[HidKey::LCtrl], HidKey::Z),
        },
        NgAction::Redo => match os {
            OsMode::Mac => push_mod_tap(out, &[HidKey::LShift, HidKey::LGui], HidKey::Z),
            OsMode::Win | OsMode::Linux => push_mod_tap(out, &[HidKey::LCtrl], HidKey::Y),
        },
        NgAction::Save => match os {
            OsMode::Mac => push_mod_tap(out, &[HidKey::LGui], HidKey::S),
            OsMode::Win | OsMode::Linux => push_mod_tap(out, &[HidKey::LCtrl], HidKey::S),
        },
        NgAction::Katakana => match os {
            OsMode::Mac => push_mod_tap(out, &[HidKey::LCtrl], HidKey::K),
            OsMode::Win | OsMode::Linux => push_mod_tap(out, &[HidKey::LCtrl], HidKey::I),
        },
        NgAction::Hiragana => match os {
            OsMode::Mac => push_mod_tap(out, &[HidKey::LCtrl], HidKey::J),
            OsMode::Win | OsMode::Linux => push_mod_tap(out, &[HidKey::LCtrl], HidKey::U),
        },
        NgAction::Eof => match os {
            OsMode::Mac => push_mod_tap(out, &[HidKey::LGui], HidKey::Down),
            OsMode::Win | OsMode::Linux => push_mod_tap(out, &[HidKey::LCtrl], HidKey::End),
        },
        NgAction::Saihenkan => match os {
            OsMode::Mac => push_repeat(out, HidKey::Lang1, 2),
            OsMode::Win | OsMode::Linux => push_tap(out, HidKey::Int4),
        },

        NgAction::CommEnt => {
            push_tap(out, HidKey::Comma);
            push_tap(out, HidKey::Enter);
        }
        NgAction::DotEnt => {
            push_tap(out, HidKey::Dot);
            push_tap(out, HidKey::Enter);
        }
        NgAction::SelectLine => {
            push_end(out, os);
            push_s_home(out, os);
        }
        NgAction::DelToEnd => {
            push_s_end(out, os);
            push_tap(out, HidKey::Backspace);
        }
        NgAction::EntEnd => {
            push_tap(out, HidKey::Enter);
            push_end(out, os);
        }
        NgAction::Ellipsis => push_unicode(out, os, unicode_delay_ms, "……"),
        NgAction::Dash => push_unicode(out, os, unicode_delay_ms, "――"),
        NgAction::McW => {
            push_unicode(out, os, unicode_delay_ms, "　　　×　　　×　　　×");
            push_tap(out, HidKey::Enter);
        }
        NgAction::McE => {
            push_home(out, os);
            push_tap(out, HidKey::Right);
            push_end(out, os);
            push_repeat(out, HidKey::Delete, 2);
            push_tap(out, HidKey::Left);
        }
        NgAction::McR => {
            push_home(out, os);
            push_tap(out, HidKey::Enter);
            push_tap(out, HidKey::Space);
            push_tap(out, HidKey::Left);
        }
        NgAction::McD => {
            push_home(out, os);
            push_tap(out, HidKey::Right);
            push_end(out, os);
            push_repeat(out, HidKey::Delete, 4);
            push_tap(out, HidKey::Left);
        }
        NgAction::McF => {
            push_home(out, os);
            push_tap(out, HidKey::Enter);
            push_repeat(out, HidKey::Space, 3);
            push_tap(out, HidKey::Left);
        }
        NgAction::McG => push_repeat(out, HidKey::Space, 3),
        NgAction::McC => {
            push_unicode(out, os, unicode_delay_ms, "」");
            push_tap(out, HidKey::Enter);
        }
        NgAction::McV => {
            push_unicode(out, os, unicode_delay_ms, "」");
            push_tap(out, HidKey::Enter);
            push_unicode(out, os, unicode_delay_ms, "「");
        }
        NgAction::McB => {
            push_unicode(out, os, unicode_delay_ms, "」");
            push_tap(out, HidKey::Enter);
            push_tap(out, HidKey::Space);
        }
    }
}
