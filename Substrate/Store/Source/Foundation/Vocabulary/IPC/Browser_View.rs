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

#[path = "Browser_View/Close_Dev_Tools.rs"]
pub mod Close_Dev_Tools;

#[path = "Browser_View/Get_Browser_Views.rs"]
pub mod Get_Browser_Views;

#[path = "Browser_View/Open_Dev_Tools.rs"]
pub mod Open_Dev_Tools;

#[path = "Browser_View/Update_Configuration.rs"]
pub mod Update_Configuration;

#[path = "Browser_View/Update_Keybindings.rs"]
pub mod Update_Keybindings;

#[path = "Browser_View/Update_Theme.rs"]
pub mod Update_Theme;
