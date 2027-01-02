//! # Store::Foundation::Vocabulary::IPC::Workspace: the `workspace` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `Workspace` IPC namespace category; each leaf
//!   holds one nameless `Const` naming its exact wire string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

#[path = "Workspace/Open_Text_Document.rs"]
pub mod Open_Text_Document;
