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

pub mod Get_Active;
pub mod List;
pub mod Set;
pub mod Get_Color_Theme;
