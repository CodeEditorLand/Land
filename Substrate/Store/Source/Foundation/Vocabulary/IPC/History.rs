//! # Store::Foundation::Vocabulary::IPC::History: the `history` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `History` IPC namespace category; each leaf
//!   holds one nameless `Const` naming its exact wire string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

pub mod Can_Go_Back;
pub mod Can_Go_Forward;
pub mod Clear;
pub mod Get_Stack;
pub mod Go_Back;
pub mod Go_Forward;
pub mod Push;
