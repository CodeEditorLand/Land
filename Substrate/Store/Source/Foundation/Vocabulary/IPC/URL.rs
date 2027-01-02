//! # Store::Foundation::Vocabulary::IPC::URL: the `url` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `URL` IPC namespace category; each leaf holds
//!   one nameless `Const` naming its exact wire string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

pub mod Open_External;
pub mod Register_External_URI_Opener;
