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

#[path = "Notification/End_Progress.rs"]
pub mod End_Progress;

#[path = "Notification/Show.rs"]
pub mod Show;

#[path = "Notification/Show_Progress.rs"]
pub mod Show_Progress;

#[path = "Notification/Update_Progress.rs"]
pub mod Update_Progress;
