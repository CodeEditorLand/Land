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

#[path = "Model/Close.rs"]
pub mod Close;

#[path = "Model/Get.rs"]
pub mod Get;

#[path = "Model/Get_All.rs"]
pub mod Get_All;

#[path = "Model/Open.rs"]
pub mod Open;

#[path = "Model/Revert.rs"]
pub mod Revert;

#[path = "Model/Set_Encoding.rs"]
pub mod Set_Encoding;

#[path = "Model/Set_Readonly.rs"]
pub mod Set_Readonly;

#[path = "Model/Update_Content.rs"]
pub mod Update_Content;
