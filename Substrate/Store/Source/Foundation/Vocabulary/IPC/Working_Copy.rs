//! # Store::Foundation::Vocabulary::IPC::Working_Copy: the `workingCopy` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `Working_Copy` IPC namespace category; each
//!   leaf holds one nameless `Const` naming its exact wire string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

pub mod Get_All_Dirty;
pub mod Get_Dirty_Count;
pub mod Is_Dirty;
pub mod Set_Dirty;
