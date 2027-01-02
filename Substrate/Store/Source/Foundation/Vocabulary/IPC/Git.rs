//! # Store::Foundation::Vocabulary::IPC::Git: the `git` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `Git` IPC namespace category; each leaf holds
//!   one nameless `Const` naming its exact wire string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

pub mod Cancel;
pub mod Checkout;
pub mod Clone;
pub mod Exec;
pub mod Fetch;
pub mod Is_Available;
pub mod Pull;
pub mod Push;
pub mod Rev_List_Count;
pub mod Rev_Parse;
