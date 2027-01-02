//! # Store::Foundation::Vocabulary::IPC::SCM: the `scm` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `SCM` IPC namespace category; each leaf holds
//!   one nameless `Const` naming its exact wire string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

#[path = "SCM/Create_Source_Control.rs"]
pub mod Create_Source_Control;

#[path = "SCM/Get_Source_Controls.rs"]
pub mod Get_Source_Controls;

#[path = "SCM/Set_Active_Provider.rs"]
pub mod Set_Active_Provider;
