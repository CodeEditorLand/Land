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

#[path = "Configuration/Get.rs"]
pub mod Get;

#[path = "Configuration/Get_Value.rs"]
pub mod Get_Value;

#[path = "Configuration/Inspect.rs"]
pub mod Inspect;

#[path = "Configuration/Lookup.rs"]
pub mod Lookup;

#[path = "Configuration/On_Did_Change.rs"]
pub mod On_Did_Change;

#[path = "Configuration/Update.rs"]
pub mod Update;

#[path = "Configuration/Update_Value.rs"]
pub mod Update_Value;
