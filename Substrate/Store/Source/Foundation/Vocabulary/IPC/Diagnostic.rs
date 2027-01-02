//! # Store::Foundation::Vocabulary::IPC::Diagnostic: the `diagnostic` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `Diagnostic` IPC namespace category; each leaf
//!   holds one nameless `Const` naming its exact wire string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

#[path = "Diagnostic/Log.rs"]
pub mod Log;

#[path = "Diagnostic/Get_Boot_Marks.rs"]
pub mod Get_Boot_Marks;
