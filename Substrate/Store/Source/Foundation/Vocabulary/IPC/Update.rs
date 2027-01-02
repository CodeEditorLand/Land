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

pub mod Apply_Update;
pub mod Check_For_Updates;
pub mod Download_Update;
pub mod Is_Latest_Version;
pub mod Quit_And_Install;
