//! # Store::Foundation::Vocabulary::IPC::Workbench: the `workbench` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `Workbench` IPC namespace category; each leaf
//!   holds one nameless `Const` naming its exact wire string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

#[path = "Workbench/Get_Configuration.rs"]
pub mod Get_Configuration;
