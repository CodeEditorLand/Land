//! # Store::Foundation::Vocabulary::IPC::Auth: the `auth` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `Auth` IPC namespace category; each leaf holds
//!   one nameless `Const` naming its exact wire string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

pub mod Create_Session;
pub mod Get_Sessions;
pub mod Remove_Session;
pub mod Validate_Token;
