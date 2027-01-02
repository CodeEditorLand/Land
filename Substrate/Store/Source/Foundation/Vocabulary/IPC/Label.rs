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

#[path = "Label/Get_Base.rs"]
pub mod Get_Base;

#[path = "Label/Get_URI.rs"]
pub mod Get_URI;

#[path = "Label/Get_Workspace.rs"]
pub mod Get_Workspace;
