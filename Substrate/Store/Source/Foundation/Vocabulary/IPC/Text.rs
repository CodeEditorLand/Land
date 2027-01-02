//! # Store::Foundation::Vocabulary::IPC::Text: the `text` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `Text` IPC namespace category; each leaf holds
//!   one nameless `Const` naming its exact wire string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

#[path = "Text/Open.rs"]
pub mod Open;
