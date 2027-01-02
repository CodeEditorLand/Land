//! # Store::Foundation::Vocabulary::IPC::Storage: the `storage` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `Storage` IPC namespace category; each leaf
//!   holds one nameless `Const` naming its exact wire string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

#[path = "Storage/Close.rs"]
pub mod Close;

#[path = "Storage/Delete.rs"]
pub mod Delete;

#[path = "Storage/Get.rs"]
pub mod Get;

#[path = "Storage/Get_Items.rs"]
pub mod Get_Items;

#[path = "Storage/Is_Used.rs"]
pub mod Is_Used;

#[path = "Storage/Keys.rs"]
pub mod Keys;

#[path = "Storage/Log_Storage.rs"]
pub mod Log_Storage;

#[path = "Storage/On_Did_Change_Items.rs"]
pub mod On_Did_Change_Items;

#[path = "Storage/Optimize.rs"]
pub mod Optimize;

#[path = "Storage/Set.rs"]
pub mod Set;

#[path = "Storage/Update_Items.rs"]
pub mod Update_Items;

#[path = "Storage/Compare_And_Swap.rs"]
pub mod Compare_And_Swap;
