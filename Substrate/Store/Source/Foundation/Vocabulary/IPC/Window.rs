//! # Store::Foundation::Vocabulary::IPC::Window: the `window` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `Window` IPC namespace category; each leaf
//!   holds one nameless `Const` naming its exact wire string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

pub mod Get_Active_Window_Count;
pub mod Reveal_Range;
pub mod Set_Title;
