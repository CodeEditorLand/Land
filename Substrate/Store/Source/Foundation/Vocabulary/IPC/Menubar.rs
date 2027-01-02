//! # Store::Foundation::Vocabulary::IPC::Menubar: the `menubar` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `Menubar` IPC namespace category; each leaf
//!   holds one nameless `Const` naming its exact wire string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

#[path = "Menubar/Update_Menubar.rs"]
pub mod Update_Menubar;
