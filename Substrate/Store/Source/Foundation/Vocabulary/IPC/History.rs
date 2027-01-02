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

#[path = "History/Can_Go_Back.rs"]
pub mod Can_Go_Back;

#[path = "History/Can_Go_Forward.rs"]
pub mod Can_Go_Forward;

#[path = "History/Clear.rs"]
pub mod Clear;

#[path = "History/Get_Stack.rs"]
pub mod Get_Stack;

#[path = "History/Go_Back.rs"]
pub mod Go_Back;

#[path = "History/Go_Forward.rs"]
pub mod Go_Forward;

#[path = "History/Push.rs"]
pub mod Push;
