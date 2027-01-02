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

pub mod Create_Source_Control;
pub mod Get_Source_Controls;
pub mod Set_Active_Provider;
