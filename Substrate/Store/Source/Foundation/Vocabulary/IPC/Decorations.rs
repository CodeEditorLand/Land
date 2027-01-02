//! # Store::Foundation::Vocabulary::IPC::Decorations: the `decorations` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `Decorations` IPC namespace category; each leaf
//!   holds one nameless `Const` naming its exact wire string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

#[path = "Decorations/Clear.rs"]
pub mod Clear;

#[path = "Decorations/Get.rs"]
pub mod Get;

#[path = "Decorations/Get_Many.rs"]
pub mod Get_Many;

#[path = "Decorations/Set.rs"]
pub mod Set;
