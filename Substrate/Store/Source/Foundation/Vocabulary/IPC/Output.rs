//! # Store::Foundation::Vocabulary::IPC::Output: the `output` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `Output` IPC namespace category; each leaf
//!   holds one nameless `Const` naming its exact wire string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

pub mod Append_Line;
pub mod Clear;
pub mod Create;
pub mod Dispose;
pub mod Replace;
pub mod Show;
pub mod Append;
