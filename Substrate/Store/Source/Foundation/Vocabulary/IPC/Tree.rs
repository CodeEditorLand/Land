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

#[path = "Tree/Checkbox_Changed.rs"]
pub mod Checkbox_Changed;

#[path = "Tree/Collapse_Element.rs"]
pub mod Collapse_Element;

#[path = "Tree/Expand_Element.rs"]
pub mod Expand_Element;

#[path = "Tree/Get_Children.rs"]
pub mod Get_Children;

#[path = "Tree/Has_Resolve.rs"]
pub mod Has_Resolve;

#[path = "Tree/Reveal.rs"]
pub mod Reveal;

#[path = "Tree/Selection_Changed.rs"]
pub mod Selection_Changed;

#[path = "Tree/Visibility_Changed.rs"]
pub mod Visibility_Changed;
