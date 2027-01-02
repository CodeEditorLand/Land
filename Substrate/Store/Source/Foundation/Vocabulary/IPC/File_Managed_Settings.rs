//! # Store::Foundation::Vocabulary::IPC::File_Managed_Settings: the `fileManagedSettings` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `File_Managed_Settings` IPC namespace category;
//!   each leaf holds one nameless `Const` naming its exact wire string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

#[path = "File_Managed_Settings/Get_Managed_Settings.rs"]
pub mod Get_Managed_Settings;

#[path = "File_Managed_Settings/Get_Raw_Managed_Settings.rs"]
pub mod Get_Raw_Managed_Settings;
