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

#[path = "Auth/Create_Session.rs"]
pub mod Create_Session;

#[path = "Auth/Get_Sessions.rs"]
pub mod Get_Sessions;

#[path = "Auth/Remove_Session.rs"]
pub mod Remove_Session;

#[path = "Auth/Validate_Token.rs"]
pub mod Validate_Token;
