//! # Store::Foundation::Vocabulary::IPC::Model: the `model` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `Model` IPC namespace category; each leaf holds
//!   one nameless `Const` naming its exact wire string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

pub mod Close;
pub mod Get;
pub mod Get_All;
pub mod Open;
pub mod Revert;
pub mod Set_Encoding;
pub mod Set_Readonly;
pub mod Update_Content;
