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

#[path = "Working_Copy/Get_All_Dirty.rs"]
pub mod Get_All_Dirty;

#[path = "Working_Copy/Get_Dirty_Count.rs"]
pub mod Get_Dirty_Count;

#[path = "Working_Copy/Is_Dirty.rs"]
pub mod Is_Dirty;

#[path = "Working_Copy/Set_Dirty.rs"]
pub mod Set_Dirty;
