//! # Store::Foundation::Vocabulary::IPC::Themes: the `themes` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `Themes` IPC namespace category; each leaf
//!   holds one nameless `Const` naming its exact wire string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

#[path = "Themes/Get_Active.rs"]
pub mod Get_Active;

#[path = "Themes/List.rs"]
pub mod List;

#[path = "Themes/Set.rs"]
pub mod Set;

#[path = "Themes/Get_Color_Theme.rs"]
pub mod Get_Color_Theme;
