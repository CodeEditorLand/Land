//! # Store::Foundation::Vocabulary::IPC::Native_Managed_Settings: the `nativeManagedSettings` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `Native_Managed_Settings` IPC namespace
//!   category; each leaf holds one nameless `Const` naming its exact wire
//!   string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

#[path = "Native_Managed_Settings/Get_Managed_Settings.rs"]
pub mod Get_Managed_Settings;

#[path = "Native_Managed_Settings/Update_Policy_Definitions.rs"]
pub mod Update_Policy_Definitions;
