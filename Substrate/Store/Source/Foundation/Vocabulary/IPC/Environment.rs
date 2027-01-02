//! # Store::Foundation::Vocabulary::IPC::Environment: the `environment` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `Environment` IPC namespace category; each leaf
//!   holds one nameless `Const` naming its exact wire string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

#[path = "Environment/Get.rs"]
pub mod Get;
