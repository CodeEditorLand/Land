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

#[path = "Git/Cancel.rs"]
pub mod Cancel;

#[path = "Git/Checkout.rs"]
pub mod Checkout;

#[path = "Git/Clone.rs"]
pub mod Clone;

#[path = "Git/Exec.rs"]
pub mod Exec;

#[path = "Git/Fetch.rs"]
pub mod Fetch;

#[path = "Git/Is_Available.rs"]
pub mod Is_Available;

#[path = "Git/Pull.rs"]
pub mod Pull;

#[path = "Git/Push.rs"]
pub mod Push;

#[path = "Git/Rev_List_Count.rs"]
pub mod Rev_List_Count;

#[path = "Git/Rev_Parse.rs"]
pub mod Rev_Parse;
