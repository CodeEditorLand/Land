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

#[path = "Extensions/Set_Disabled.rs"]
pub mod Set_Disabled;

#[path = "Extensions/Activate.rs"]
pub mod Activate;

#[path = "Extensions/Download.rs"]
pub mod Download;

#[path = "Extensions/Get.rs"]
pub mod Get;

#[path = "Extensions/Get_All.rs"]
pub mod Get_All;

#[path = "Extensions/Get_Core_Translation.rs"]
pub mod Get_Core_Translation;

#[path = "Extensions/Get_Extensions.rs"]
pub mod Get_Extensions;

#[path = "Extensions/Get_Extensions_Control_Manifest.rs"]
pub mod Get_Extensions_Control_Manifest;

#[path = "Extensions/Get_Installed.rs"]
pub mod Get_Installed;

#[path = "Extensions/Get_Manifest.rs"]
pub mod Get_Manifest;

#[path = "Extensions/Get_Recommendations.rs"]
pub mod Get_Recommendations;

#[path = "Extensions/Get_Uninstalled.rs"]
pub mod Get_Uninstalled;

#[path = "Extensions/Install.rs"]
pub mod Install;

#[path = "Extensions/Is_Active.rs"]
pub mod Is_Active;

#[path = "Extensions/Query.rs"]
pub mod Query;

#[path = "Extensions/Reinstall.rs"]
pub mod Reinstall;

#[path = "Extensions/Reset_Pinned_State_For_All_User_Extensions.rs"]
pub mod Reset_Pinned_State_For_All_User_Extensions;

#[path = "Extensions/Scan_System_Extensions.rs"]
pub mod Scan_System_Extensions;

#[path = "Extensions/Scan_User_Extensions.rs"]
pub mod Scan_User_Extensions;

#[path = "Extensions/Search.rs"]
pub mod Search;

#[path = "Extensions/Uninstall.rs"]
pub mod Uninstall;

#[path = "Extensions/Update_Metadata.rs"]
pub mod Update_Metadata;
