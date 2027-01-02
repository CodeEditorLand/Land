//! # Store::Foundation::Vocabulary::IPC::Tree: the `tree` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `Tree` IPC namespace category; each leaf holds
//!   one nameless `Const` naming its exact wire string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

pub mod Checkbox_Changed;
pub mod Collapse_Element;
pub mod Expand_Element;
pub mod Get_Children;
pub mod Has_Resolve;
pub mod Reveal;
pub mod Selection_Changed;
pub mod Visibility_Changed;
