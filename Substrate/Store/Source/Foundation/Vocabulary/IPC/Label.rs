//! # Store::Foundation::Vocabulary::IPC::Label: the `label` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `Label` IPC namespace category; each leaf holds
//!   one nameless `Const` naming its exact wire string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

pub mod Get_Base;
pub mod Get_URI;
pub mod Get_Workspace;
