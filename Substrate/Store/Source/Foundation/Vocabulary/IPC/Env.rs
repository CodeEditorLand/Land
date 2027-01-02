//! # Store::Foundation::Vocabulary::IPC::Env: the `env` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `Env` IPC namespace category; each leaf holds
//!   one nameless `Const` naming its exact wire string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

pub mod As_External_URI;
pub mod Resolve_External_URI;
