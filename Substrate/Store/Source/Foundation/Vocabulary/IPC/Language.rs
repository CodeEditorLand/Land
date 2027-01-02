//! # Store::Foundation::Vocabulary::IPC::Language: the `language` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `Language` IPC namespace category; each leaf
//!   holds one nameless `Const` naming its exact wire string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

pub mod Cancel_Request;
pub mod Get_Languages;
pub mod Prepare_Call_Hierarchy;
pub mod Prepare_Type_Hierarchy;
pub mod Provide_Call_Hierarchy_Incoming_Calls;
pub mod Provide_Call_Hierarchy_Outgoing_Calls;
pub mod Provide_Inline_Completions;
pub mod Provide_Linked_Editing_Ranges;
pub mod Provide_Type_Hierarchy_Subtypes;
pub mod Provide_Type_Hierarchy_Supertypes;
