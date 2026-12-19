use crate::keycode::{
    B_A as A, B_B as B, B_C as C, B_COMM as COMM, B_D as D, B_DOT as DOT, B_E as E, B_F as F,
    B_G as G, B_H as H, B_I as I, B_J as J, B_K as K, B_L as L, B_M as M, B_N as N, B_O as O,
    B_P as P, B_Q as Q, B_R as R, B_S as S, B_SCLN as SCLN, B_SHFT as SHFT, B_SLSH as SLSH,
    B_T as T, B_U as U, B_V as V, B_W as W, B_X as X, B_Y as Y, B_Z as Z,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ShiftKind {
    None = 0,
    Shft = 1,
    Df = 2,
    Cv = 3,
    Jk = 4,
    Mc = 5,
}

impl ShiftKind {
    pub const fn mask(self) -> u32 {
        match self {
            Self::None => 0,
            Self::Shft => SHFT,
            Self::Df => D | F,
            Self::Cv => C | V,
            Self::Jk => J | K,
            Self::Mc => M | COMM,
        }
    }

    pub const fn len(self) -> usize {
        match self {
            Self::None => 0,
            Self::Shft => 1,
            Self::Df | Self::Cv | Self::Jk | Self::Mc => 2,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NgAction {
    Kana(&'static str),
    Unicode(&'static str),
    NgOn,
    NgOff,
    Left,
    Right,
    Up,
    Down,
    SLeft,
    SRight,
    SUp,
    SDown,
    SLeft7,
    SRight7,
    SUp7,
    SDown7,
    Home,
    End,
    SHome,
    SEnd,
    SelectLine,
    DelToEnd,
    EntEnd,
    SEsc3,
    Cut,
    Copy,
    Paste,
    Undo,
    Redo,
    Save,
    Katakana,
    Hiragana,
    Saihenkan,
    Eof,
    Ellipsis,
    Dash,
    McW,
    McE,
    McR,
    McD,
    McF,
    McG,
    McC,
    McV,
    McB,
    Bspc,
    Del,
    Ent,
    Slsh,
    CommEnt,
    DotEnt,
}

#[derive(Debug, Clone, Copy)]
pub struct DicEntry {
    pub shift: ShiftKind,
    pub douji: u32,
    pub action: NgAction,
}

macro_rules! kana {
    ($shift:ident, $douji:expr, $s:literal) => {
        DicEntry {
            shift: ShiftKind::$shift,
            douji: $douji,
            action: NgAction::Kana($s),
        }
    };
}

macro_rules! uc {
    ($shift:ident, $douji:expr, $s:literal) => {
        DicEntry {
            shift: ShiftKind::$shift,
            douji: $douji,
            action: NgAction::Unicode($s),
        }
    };
}

macro_rules! act {
    ($shift:ident, $douji:expr, $act:ident) => {
        DicEntry {
            shift: ShiftKind::$shift,
            douji: $douji,
            action: NgAction::$act,
        }
    };
}

/// Naginata-shiki v18 dictionary (232 entries, stored in flash).
#[rustfmt::skip]
pub const DIC: &[DicEntry] = &[
    // --- 単打 ---
    kana!(None, SHFT              , " "),
    kana!(None, W                 , "ki"),
    kana!(None, E                 , "te"),
    kana!(None, R                 , "si"),
    act! (None, T                 , Left),
    act! (None, Y                 , Right),
    act! (None, U                 , Bspc),
    kana!(None, I                 , "ru"),
    kana!(None, O                 , "su"),
    kana!(None, P                 , "he"),
    kana!(None, A                 , "ro"),
    kana!(None, S                 , "ke"),
    kana!(None, D                 , "to"),
    kana!(None, F                 , "ka"),
    kana!(None, G                 , "xtu"),
    kana!(None, H                 , "ku"),
    kana!(None, J                 , "a"),
    kana!(None, K                 , "i"),
    kana!(None, L                 , "u"),
    kana!(None, SCLN              , "-"),
    kana!(None, Z                 , "ho"),
    kana!(None, X                 , "hi"),
    kana!(None, C                 , "ha"),
    kana!(None, V                 , "ko"),
    kana!(None, B                 , "so"),
    kana!(None, N                 , "ta"),
    kana!(None, M                 , "na"),
    kana!(None, COMM              , "nn"),
    kana!(None, DOT               , "ra"),
    kana!(None, SLSH              , "re"),

    // --- センターシフト (Space / Enter) ---
    kana!(Shft, W                 , "ne"),
    kana!(Shft, E                 , "ri"),
    kana!(Shft, R                 , "me"),
    act! (Shft, T                 , SLeft),
    act! (Shft, Y                 , SRight),
    kana!(Shft, U                 , "sa"),
    kana!(Shft, I                 , "yo"),
    kana!(Shft, O                 , "e"),
    kana!(Shft, P                 , "yu"),
    kana!(Shft, A                 , "se"),
    kana!(Shft, S                 , "mi"),
    kana!(Shft, D                 , "ni"),
    kana!(Shft, F                 , "ma"),
    kana!(Shft, G                 , "ti"),
    kana!(Shft, H                 , "ya"),
    kana!(Shft, J                 , "no"),
    kana!(Shft, K                 , "mo"),
    kana!(Shft, L                 , "tu"),
    kana!(Shft, SCLN              , "hu"),
    kana!(Shft, Z                 , "ho"),
    kana!(Shft, X                 , "hi"),
    kana!(Shft, C                 , "wo"),
    act! (Shft, V                 , CommEnt),
    kana!(Shft, B                 , "nu"),
    kana!(Shft, N                 , "o"),
    act! (Shft, M                 , DotEnt),
    kana!(Shft, COMM              , "mu"),
    kana!(Shft, DOT               , "wa"),
    kana!(Shft, SLSH              , "re"),

    // --- 濁音 ---
    kana!(None, F | U             , "za"),
    kana!(None, F | O             , "zu"),
    kana!(None, F | P             , "be"),
    kana!(None, F | H             , "gu"),
    kana!(None, F | L             , "du"),
    kana!(None, F | SCLN          , "bu"),
    kana!(None, F | N             , "da"),
    kana!(None, J | W             , "gi"),
    kana!(None, J | E             , "de"),
    kana!(None, J | R             , "zi"),
    kana!(None, J | A             , "ze"),
    kana!(None, J | S             , "ge"),
    kana!(None, J | D             , "do"),
    kana!(None, J | F             , "ga"),
    kana!(None, J | G             , "di"),
    kana!(None, J | Z             , "bo"),
    kana!(None, J | X             , "bi"),
    kana!(None, J | C             , "ba"),
    kana!(None, J | V             , "go"),

    kana!(None, J | B             , "zo"),

    // --- 半濁音 ---
    kana!(None, V | P             , "pe"),
    kana!(None, V | SCLN          , "pu"),
    kana!(None, M | Z             , "po"),
    kana!(None, M | X             , "pi"),

    kana!(None, M | C             , "pa"),

    // --- 小書き ---
    kana!(None, Q | I             , "xyo"),
    kana!(None, Q | O             , "xe"),
    kana!(None, Q | P             , "xyu"),
    kana!(None, Q | S             , "xke"),
    kana!(None, F | Q             , "xka"),
    kana!(None, Q | H             , "xya"),
    kana!(None, J | Q             , "xa"),
    kana!(None, Q | K             , "xi"),
    kana!(None, Q | L             , "xu"),
    kana!(None, Q | N             , "xo"),

    kana!(None, Q | DOT           , "xwa"),

    // --- 拗音 ---
    kana!(None, H | W             , "kya"),
    kana!(None, H | E             , "rya"),
    kana!(None, H | R             , "sya"),
    kana!(None, H | S             , "mya"),
    kana!(None, H | D             , "nya"),
    kana!(None, H | G             , "tya"),
    kana!(None, H | X             , "hya"),
    kana!(None, P | W             , "kyu"),
    kana!(None, P | E             , "ryu"),
    kana!(None, P | R             , "syu"),
    kana!(None, P | S             , "myu"),
    kana!(None, P | D             , "nyu"),
    kana!(None, P | G             , "tyu"),
    kana!(None, P | X             , "hyu"),
    kana!(None, W | I             , "kyo"),
    kana!(None, E | I             , "ryo"),
    kana!(None, R | I             , "syo"),
    kana!(None, I | S             , "myo"),
    kana!(None, I | D             , "nyo"),
    kana!(None, I | G             , "tyo"),

    kana!(None, I | X             , "hyo"),

    // --- 濁拗音・半濁拗音 ---
    kana!(None, J | H | W         , "gya"),
    kana!(None, J | H | R         , "zya"),
    kana!(None, J | H | G         , "dya"),
    kana!(None, J | H | X         , "bya"),
    kana!(None, J | P | W         , "gyu"),
    kana!(None, J | P | R         , "zyu"),
    kana!(None, J | P | G         , "dyu"),
    kana!(None, J | P | X         , "byu"),
    kana!(None, J | W | I         , "gyo"),
    kana!(None, J | R | I         , "zyo"),
    kana!(None, J | I | G         , "dyo"),
    kana!(None, J | I | X         , "byo"),
    kana!(None, M | I | X         , "pyo"),
    kana!(None, M | P | X         , "pyu"),

    kana!(None, M | H | X         , "pya"),

    // --- 外来音 ---
    kana!(None, M | P | E         , "texyu"),
    kana!(None, M | E | K         , "thi"),
    kana!(None, J | P | E         , "dhu"),
    kana!(None, J | E | K         , "dhi"),
    kana!(None, M | D | L         , "toxu"),
    kana!(None, J | D | L         , "doxu"),
    kana!(None, M | O | R         , "sye"),
    kana!(None, M | O | G         , "tye"),
    kana!(None, J | O | R         , "zye"),
    kana!(None, J | O | G         , "dye"),
    kana!(None, V | O | SCLN      , "fe"),
    kana!(None, V | P | SCLN      , "fyu"),
    kana!(None, J | V | SCLN      , "fa"),
    kana!(None, V | K | SCLN      , "fi"),
    kana!(None, V | SCLN | N      , "fo"),
    kana!(None, F | O | L         , "ve"),
    kana!(None, F | P | L         , "vuxyu"),
    kana!(None, J | F | L         , "va"),
    kana!(None, F | K | L         , "vi"),
    kana!(None, F | L | SCLN      , "vu"),
    kana!(None, F | L | N         , "vo"),
    kana!(None, V | O | L         , "we"),
    kana!(None, V | K | L         , "wi"),
    kana!(None, V | L | N         , "uxo"),
    kana!(None, V | O | K         , "ixe"),
    kana!(None, J | V | L         , "tsa"),
    kana!(None, V | H | O         , "kuxe"),
    kana!(None, J | V | H         , "kuxa"),
    kana!(None, V | H | K         , "kuxi"),
    kana!(None, V | H | N         , "kuxo"),
    kana!(None, V | H | DOT       , "kuxwa"),
    kana!(None, F | H | O         , "guxe"),
    kana!(None, J | F | H         , "guxa"),
    kana!(None, F | H | K         , "guxi"),
    kana!(None, F | H | N         , "guxo"),

    kana!(None, F | H | DOT       , "guxwa"),

    // --- 薙刀式 ON/OFF・Enter ---
    act! (None, J | H             , NgOn),
    act! (Shft, J | H             , NgOn),
    act! (None, F | G             , NgOff),
    act! (Shft, F | G             , NgOff),
    act! (None, M | V             , Ent),
    act! (Shft, M | V             , Ent),

    // --- 編集モード: D+F ---
    act! (Df  , Y                 , Home),
    act! (Df  , U                 , DelToEnd),
    act! (Df  , I                 , Saihenkan),
    act! (Df  , O                 , Del),
    act! (Df  , P                 , SEsc3),
    act! (Df  , H                 , EntEnd),
    act! (Df  , J                 , Up),
    act! (Df  , K                 , SUp),
    act! (Df  , L                 , SUp7),
    act! (Df  , SCLN              , Katakana),
    act! (Df  , N                 , End),
    act! (Df  , M                 , Down),
    act! (Df  , COMM              , SDown),
    act! (Df  , DOT               , SDown7),
    act! (Df  , SLSH              , Hiragana),

    // --- 編集モード: J+K ---
    act! (Jk  , Q                 , Eof),
    uc!  (Jk  , W                 , "／"),
    act! (Jk  , R                 , Save),
    act! (Jk  , T                 , Slsh),
    act! (Jk  , A                 , Ellipsis),
    uc!  (Jk  , S                 , "『"),
    uc!  (Jk  , D                 , "？"),
    uc!  (Jk  , F                 , "「"),
    uc!  (Jk  , G                 , "（"),
    act! (Jk  , Z                 , Dash),
    uc!  (Jk  , X                 , "』"),
    uc!  (Jk  , C                 , "！"),
    uc!  (Jk  , V                 , "」"),
    uc!  (Jk  , B                 , "）"),

    // --- 編集モード: C+V ---
    act! (Cv  , Y                 , SHome),
    act! (Cv  , U                 , Cut),
    act! (Cv  , I                 , Saihenkan),
    act! (Cv  , O                 , Paste),
    act! (Cv  , P                 , Undo),
    act! (Cv  , H                 , Copy),
    act! (Cv  , J                 , Left),
    act! (Cv  , K                 , Right),
    act! (Cv  , L                 , SLeft7),
    act! (Cv  , SCLN              , SRight7),
    act! (Cv  , N                 , SEnd),
    act! (Cv  , M                 , SLeft),
    act! (Cv  , COMM              , SRight),
    act! (Cv  , DOT               , SelectLine),
    act! (Cv  , SLSH              , Redo),

    // --- 編集モード: M+, ---
    uc!  (Mc  , Q                 , "｜"),
    act! (Mc  , W                 , McW),
    act! (Mc  , E                 , McE),
    act! (Mc  , R                 , McR),
    uc!  (Mc  , T                 , "○"),
    uc!  (Mc  , A                 , "《"),
    uc!  (Mc  , S                 , "【"),
    act! (Mc  , D                 , McD),
    act! (Mc  , F                 , McF),
    act! (Mc  , G                 , McG),
    uc!  (Mc  , Z                 , "》"),
    uc!  (Mc  , X                 , "】"),
    act! (Mc  , C                 , McC),
    act! (Mc  , V                 , McV),
    act! (Mc  , B                 , McB),
];
