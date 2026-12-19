#![cfg_attr(not(test), no_std)]

pub mod dict_v18;
pub mod edit_mode;
pub mod engine;
pub mod keycode;

pub use edit_mode::OutputBuf;
pub use engine::{NaginataConfig, NaginataEngine};
pub use keycode::{HidKey, NgKey, OsMode, OutputOp};
