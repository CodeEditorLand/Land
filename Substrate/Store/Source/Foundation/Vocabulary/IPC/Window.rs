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

#[path = "Window/Get_Active_Window_Count.rs"]
pub mod Get_Active_Window_Count;

#[path = "Window/Reveal_Range.rs"]
pub mod Reveal_Range;

#[path = "Window/Set_Title.rs"]
pub mod Set_Title;
