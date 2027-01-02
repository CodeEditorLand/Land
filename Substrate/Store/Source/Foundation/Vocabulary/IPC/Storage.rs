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

pub mod Close;
pub mod Delete;
pub mod Get;
pub mod Get_Items;
pub mod Is_Used;
pub mod Keys;
pub mod Log_Storage;
pub mod On_Did_Change_Items;
pub mod Optimize;
pub mod Set;
pub mod Update_Items;
pub mod Compare_And_Swap;
