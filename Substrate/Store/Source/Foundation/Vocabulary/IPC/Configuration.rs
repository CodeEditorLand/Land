//! # Store::Foundation::Vocabulary::IPC::Configuration: the `configuration` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `Configuration` IPC namespace category; each
//!   leaf holds one nameless `Const` naming its exact wire string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

pub mod Get;
pub mod Get_Value;
pub mod Inspect;
pub mod Lookup;
pub mod On_Did_Change;
pub mod Update;
pub mod Update_Value;
