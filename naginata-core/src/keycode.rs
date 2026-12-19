/// Naginata-shiki v18 logical keys (NGQ..NGSLSH = bit 0..29, NGSFT/NGSFT2 = bit 30).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum NgKey {
    Q = 0,
    W = 1,
    E = 2,
    R = 3,
    T = 4,
    Y = 5,
    U = 6,
    I = 7,
    O = 8,
    P = 9,
    A = 10,
    S = 11,
    D = 12,
    F = 13,
    G = 14,
    H = 15,
    J = 16,
    K = 17,
    L = 18,
    Scln = 19,
    Z = 20,
    X = 21,
    C = 22,
    V = 23,
    B = 24,
    N = 25,
    M = 26,
    Comm = 27,
    Dot = 28,
    Slsh = 29,
    Sft = 30,
    Sft2 = 31,
}

pub const B_Q: u32 = 1 << 0;
pub const B_W: u32 = 1 << 1;
pub const B_E: u32 = 1 << 2;
pub const B_R: u32 = 1 << 3;
pub const B_T: u32 = 1 << 4;
pub const B_Y: u32 = 1 << 5;
pub const B_U: u32 = 1 << 6;
pub const B_I: u32 = 1 << 7;
pub const B_O: u32 = 1 << 8;
pub const B_P: u32 = 1 << 9;
pub const B_A: u32 = 1 << 10;
pub const B_S: u32 = 1 << 11;
pub const B_D: u32 = 1 << 12;
pub const B_F: u32 = 1 << 13;
pub const B_G: u32 = 1 << 14;
pub const B_H: u32 = 1 << 15;
pub const B_J: u32 = 1 << 16;
pub const B_K: u32 = 1 << 17;
pub const B_L: u32 = 1 << 18;
pub const B_SCLN: u32 = 1 << 19;
pub const B_Z: u32 = 1 << 20;
pub const B_X: u32 = 1 << 21;
pub const B_C: u32 = 1 << 22;
pub const B_V: u32 = 1 << 23;
pub const B_B: u32 = 1 << 24;
pub const B_N: u32 = 1 << 25;
pub const B_M: u32 = 1 << 26;
pub const B_COMM: u32 = 1 << 27;
pub const B_DOT: u32 = 1 << 28;
pub const B_SLSH: u32 = 1 << 29;
pub const B_SHFT: u32 = 1 << 30;

impl NgKey {
    pub const fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(Self::Q),
            1 => Some(Self::W),
            2 => Some(Self::E),
            3 => Some(Self::R),
            4 => Some(Self::T),
            5 => Some(Self::Y),
            6 => Some(Self::U),
            7 => Some(Self::I),
            8 => Some(Self::O),
            9 => Some(Self::P),
            10 => Some(Self::A),
            11 => Some(Self::S),
            12 => Some(Self::D),
            13 => Some(Self::F),
            14 => Some(Self::G),
            15 => Some(Self::H),
            16 => Some(Self::J),
            17 => Some(Self::K),
            18 => Some(Self::L),
            19 => Some(Self::Scln),
            20 => Some(Self::Z),
            21 => Some(Self::X),
            22 => Some(Self::C),
            23 => Some(Self::V),
            24 => Some(Self::B),
            25 => Some(Self::N),
            26 => Some(Self::M),
            27 => Some(Self::Comm),
            28 => Some(Self::Dot),
            29 => Some(Self::Slsh),
            30 => Some(Self::Sft),
            31 => Some(Self::Sft2),
            _ => None,
        }
    }

    pub const fn bit(self) -> u32 {
        match self {
            Self::Sft | Self::Sft2 => B_SHFT,
            _ => 1u32 << (self as u8),
        }
    }

    pub const fn is_shift(self) -> bool {
        matches!(self, Self::Sft | Self::Sft2)
    }

    /// Underlying QWERTY HID key for passthrough when a modifier (Ctrl/Gui/Alt) is held.
    pub const fn passthrough_hid(self) -> HidKey {
        match self {
            Self::Q => HidKey::Q,
            Self::W => HidKey::W,
            Self::E => HidKey::E,
            Self::R => HidKey::R,
            Self::T => HidKey::T,
            Self::Y => HidKey::Y,
            Self::U => HidKey::U,
            Self::I => HidKey::I,
            Self::O => HidKey::O,
            Self::P => HidKey::P,
            Self::A => HidKey::A,
            Self::S => HidKey::S,
            Self::D => HidKey::D,
            Self::F => HidKey::F,
            Self::G => HidKey::G,
            Self::H => HidKey::H,
            Self::J => HidKey::J,
            Self::K => HidKey::K,
            Self::L => HidKey::L,
            Self::Scln => HidKey::Semicolon,
            Self::Z => HidKey::Z,
            Self::X => HidKey::X,
            Self::C => HidKey::C,
            Self::V => HidKey::V,
            Self::B => HidKey::B,
            Self::N => HidKey::N,
            Self::M => HidKey::M,
            Self::Comm => HidKey::Comma,
            Self::Dot => HidKey::Dot,
            Self::Slsh => HidKey::Slash,
            Self::Sft => HidKey::Space,
            Self::Sft2 => HidKey::Enter,
        }
    }
}

/// Standard USB HID Keyboard Usage IDs used by Naginata output.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum HidKey {
    A = 0x04,
    B = 0x05,
    C = 0x06,
    D = 0x07,
    E = 0x08,
    F = 0x09,
    G = 0x0A,
    H = 0x0B,
    I = 0x0C,
    J = 0x0D,
    K = 0x0E,
    L = 0x0F,
    M = 0x10,
    N = 0x11,
    O = 0x12,
    P = 0x13,
    Q = 0x14,
    R = 0x15,
    S = 0x16,
    T = 0x17,
    U = 0x18,
    V = 0x19,
    W = 0x1A,
    X = 0x1B,
    Y = 0x1C,
    Z = 0x1D,
    Kc1 = 0x1E,
    Kc2 = 0x1F,
    Kc3 = 0x20,
    Kc4 = 0x21,
    Kc5 = 0x22,
    Kc6 = 0x23,
    Kc7 = 0x24,
    Kc8 = 0x25,
    Kc9 = 0x26,
    Kc0 = 0x27,
    Enter = 0x28,
    Escape = 0x29,
    Backspace = 0x2A,
    Tab = 0x2B,
    Space = 0x2C,
    Minus = 0x2D,
    Semicolon = 0x33,
    Comma = 0x36,
    Dot = 0x37,
    Slash = 0x38,
    Home = 0x4A,
    Delete = 0x4C,
    End = 0x4D,
    Right = 0x4F,
    Left = 0x50,
    Down = 0x51,
    Up = 0x52,
    /// Henkan (JP conversion key, used for IME ON on Win/Linux)
    Int4 = 0x8A,
    /// Muhenkan (JP non-conversion key, used for IME OFF on Win/Linux)
    Int5 = 0x8B,
    /// Kana (used for IME ON on macOS)
    Lang1 = 0x90,
    /// Eisu (used for IME OFF on macOS)
    Lang2 = 0x91,
    LCtrl = 0xE0,
    LShift = 0xE1,
    LAlt = 0xE2,
    LGui = 0xE3,
    RCtrl = 0xE4,
    RShift = 0xE5,
    RAlt = 0xE6,
    RGui = 0xE7,
}

impl HidKey {
    pub const fn from_ascii(ch: u8) -> Option<Self> {
        match ch {
            b'0' => Some(Self::Kc0),
            b'1' => Some(Self::Kc1),
            b'2' => Some(Self::Kc2),
            b'3' => Some(Self::Kc3),
            b'4' => Some(Self::Kc4),
            b'5' => Some(Self::Kc5),
            b'6' => Some(Self::Kc6),
            b'7' => Some(Self::Kc7),
            b'8' => Some(Self::Kc8),
            b'9' => Some(Self::Kc9),
            b'a' => Some(Self::A),
            b'b' => Some(Self::B),
            b'c' => Some(Self::C),
            b'd' => Some(Self::D),
            b'e' => Some(Self::E),
            b'f' => Some(Self::F),
            b'g' => Some(Self::G),
            b'h' => Some(Self::H),
            b'i' => Some(Self::I),
            b'j' => Some(Self::J),
            b'k' => Some(Self::K),
            b'l' => Some(Self::L),
            b'm' => Some(Self::M),
            b'n' => Some(Self::N),
            b'o' => Some(Self::O),
            b'p' => Some(Self::P),
            b'q' => Some(Self::Q),
            b'r' => Some(Self::R),
            b's' => Some(Self::S),
            b't' => Some(Self::T),
            b'u' => Some(Self::U),
            b'v' => Some(Self::V),
            b'w' => Some(Self::W),
            b'x' => Some(Self::X),
            b'y' => Some(Self::Y),
            b'z' => Some(Self::Z),
            b'-' => Some(Self::Minus),
            b',' => Some(Self::Comma),
            b'.' => Some(Self::Dot),
            b' ' => Some(Self::Space),
            _ => None,
        }
    }

    /// Returns modifier bit (0..7) if this key is a HID modifier key (0xE0..=0xE7).
    pub const fn modifier_bit(self) -> Option<u8> {
        let code = self as u8;
        if code >= 0xE0 && code <= 0xE7 {
            Some(1u8 << (code - 0xE0))
        } else {
            None
        }
    }
}

/// Target host OS mode for edit-mode shortcuts, IME keys, and Unicode input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum OsMode {
    Win = 0,
    Mac = 1,
    Linux = 2,
}

impl OsMode {
    pub const fn to_u8(self) -> u8 {
        self as u8
    }

    pub const fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(Self::Win),
            1 => Some(Self::Mac),
            2 => Some(Self::Linux),
            _ => None,
        }
    }
}

/// Output operations produced by `NaginataEngine`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputOp {
    Press(HidKey),
    Release(HidKey),
    Delay(u16),
    /// Request firmware to activate Naginata layer (Layer 1)
    NaginataOn,
    /// Request firmware to deactivate Naginata layer (return to Layer 0)
    NaginataOff,
}
