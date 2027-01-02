//! # Store::Foundation::Vocabulary::IPC::Extensions: the `extensions` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `Extensions` IPC namespace category; each leaf
//!   holds one nameless `Const` naming its exact wire string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

pub mod Set_Disabled;
pub mod Activate;
pub mod Download;
pub mod Get;
pub mod Get_All;
pub mod Get_Core_Translation;
pub mod Get_Extensions;
pub mod Get_Extensions_Control_Manifest;
pub mod Get_Installed;
pub mod Get_Manifest;
pub mod Get_Recommendations;
pub mod Get_Uninstalled;
pub mod Install;
pub mod Is_Active;
pub mod Query;
pub mod Reinstall;
pub mod Reset_Pinned_State_For_All_User_Extensions;
pub mod Scan_System_Extensions;
pub mod Scan_User_Extensions;
pub mod Search;
pub mod Uninstall;
pub mod Update_Metadata;
