//! # Store::Foundation::Vocabulary::IPC::Notification: the `notification` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `Notification` IPC namespace category; each
//!   leaf holds one nameless `Const` naming its exact wire string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

pub mod End_Progress;
pub mod Show;
pub mod Show_Progress;
pub mod Update_Progress;
