//! # Store::Foundation::Vocabulary::IPC::Languages: the `languages` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `Languages` IPC namespace category; each leaf
//!   holds one nameless `Const` naming its exact wire string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

#[path = "Languages/Get_All.rs"]
pub mod Get_All;

#[path = "Languages/Get_Encoded_Language_ID.rs"]
pub mod Get_Encoded_Language_ID;

#[path = "Languages/Get_Languages.rs"]
pub mod Get_Languages;
