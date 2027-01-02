//! # Store::Foundation::Vocabulary::IPC::Terminal: the `terminal` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `Terminal` IPC namespace category; each leaf
//!   holds one nameless `Const` naming its exact wire string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

#[path = "Terminal/Create.rs"]
pub mod Create;

#[path = "Terminal/Dispose.rs"]
pub mod Dispose;

#[path = "Terminal/Hide.rs"]
pub mod Hide;

#[path = "Terminal/Layout_Info.rs"]
pub mod Layout_Info;

#[path = "Terminal/Send_Text.rs"]
pub mod Send_Text;

#[path = "Terminal/Show.rs"]
pub mod Show;
