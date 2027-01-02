//! # Store::Foundation::Vocabulary::IPC::Log: the `log` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `Log` IPC namespace category; each leaf holds
//!   one nameless `Const` naming its exact wire string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

#[path = "Log/Create_Logger.rs"]
pub mod Create_Logger;

#[path = "Log/Register_Logger.rs"]
pub mod Register_Logger;
