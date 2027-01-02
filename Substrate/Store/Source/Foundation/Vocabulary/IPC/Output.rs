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

#[path = "Output/Append_Line.rs"]
pub mod Append_Line;

#[path = "Output/Clear.rs"]
pub mod Clear;

#[path = "Output/Create.rs"]
pub mod Create;

#[path = "Output/Dispose.rs"]
pub mod Dispose;

#[path = "Output/Replace.rs"]
pub mod Replace;

#[path = "Output/Show.rs"]
pub mod Show;

#[path = "Output/Append.rs"]
pub mod Append;
