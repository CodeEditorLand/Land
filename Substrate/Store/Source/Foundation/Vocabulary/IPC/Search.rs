//! # Store::Foundation::Vocabulary::IPC::Search: the `search` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `Search` IPC namespace category; each leaf
//!   holds one nameless `Const` naming its exact wire string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

pub mod Cancel;
pub mod Clear_Cache;
pub mod File_Search;
pub mod Find_Files;
pub mod Find_In_Files;
pub mod On_Did_Change_Result;
pub mod Search_File;
pub mod Search_Text;
pub mod Text_Search;
