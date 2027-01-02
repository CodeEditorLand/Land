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

pub mod Clear;
pub mod Get;
pub mod Get_Many;
pub mod Set;
