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

#[path = "Search/Cancel.rs"]
pub mod Cancel;

#[path = "Search/Clear_Cache.rs"]
pub mod Clear_Cache;

#[path = "Search/File_Search.rs"]
pub mod File_Search;

#[path = "Search/Find_Files.rs"]
pub mod Find_Files;

#[path = "Search/Find_In_Files.rs"]
pub mod Find_In_Files;

#[path = "Search/On_Did_Change_Result.rs"]
pub mod On_Did_Change_Result;

#[path = "Search/Search_File.rs"]
pub mod Search_File;

#[path = "Search/Search_Text.rs"]
pub mod Search_Text;

#[path = "Search/Text_Search.rs"]
pub mod Text_Search;
