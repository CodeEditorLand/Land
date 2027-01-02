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

pub mod Create;
pub mod Dispose;
pub mod Hide;
pub mod Layout_Info;
pub mod Send_Text;
pub mod Show;
