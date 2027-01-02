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

#[path = "Language/Cancel_Request.rs"]
pub mod Cancel_Request;

#[path = "Language/Get_Languages.rs"]
pub mod Get_Languages;

#[path = "Language/Prepare_Call_Hierarchy.rs"]
pub mod Prepare_Call_Hierarchy;

#[path = "Language/Prepare_Type_Hierarchy.rs"]
pub mod Prepare_Type_Hierarchy;

#[path = "Language/Provide_Call_Hierarchy_Incoming_Calls.rs"]
pub mod Provide_Call_Hierarchy_Incoming_Calls;

#[path = "Language/Provide_Call_Hierarchy_Outgoing_Calls.rs"]
pub mod Provide_Call_Hierarchy_Outgoing_Calls;

#[path = "Language/Provide_Inline_Completions.rs"]
pub mod Provide_Inline_Completions;

#[path = "Language/Provide_Linked_Editing_Ranges.rs"]
pub mod Provide_Linked_Editing_Ranges;

#[path = "Language/Provide_Type_Hierarchy_Subtypes.rs"]
pub mod Provide_Type_Hierarchy_Subtypes;

#[path = "Language/Provide_Type_Hierarchy_Supertypes.rs"]
pub mod Provide_Type_Hierarchy_Supertypes;
