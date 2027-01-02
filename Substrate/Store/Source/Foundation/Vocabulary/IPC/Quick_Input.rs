//! # Store::Foundation::Vocabulary::IPC::Quick_Input: the `quickInput` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `Quick_Input` IPC namespace category; each leaf
//!   holds one nameless `Const` naming its exact wire string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

#[path = "Quick_Input/Show_Input_Box.rs"]
pub mod Show_Input_Box;

#[path = "Quick_Input/Show_Quick_Pick.rs"]
pub mod Show_Quick_Pick;
