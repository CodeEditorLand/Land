//! # Store::Foundation::Vocabulary::IPC::Browser_View: the `browserView` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `Browser_View` IPC namespace category; each
//!   leaf holds one nameless `Const` naming its exact wire string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

pub mod Close_Dev_Tools;
pub mod Get_Browser_Views;
pub mod Open_Dev_Tools;
pub mod Update_Configuration;
pub mod Update_Keybindings;
pub mod Update_Theme;
