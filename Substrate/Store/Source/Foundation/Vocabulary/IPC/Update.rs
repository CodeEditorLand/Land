//! # Store::Foundation::Vocabulary::IPC::Update: the `update` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `Update` IPC namespace category; each leaf
//!   holds one nameless `Const` naming its exact wire string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

#[path = "Update/Apply_Update.rs"]
pub mod Apply_Update;

#[path = "Update/Check_For_Updates.rs"]
pub mod Check_For_Updates;

#[path = "Update/Download_Update.rs"]
pub mod Download_Update;

#[path = "Update/Is_Latest_Version.rs"]
pub mod Is_Latest_Version;

#[path = "Update/Quit_And_Install.rs"]
pub mod Quit_And_Install;
