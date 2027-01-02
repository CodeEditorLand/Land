//! # Store::Foundation::Vocabulary::IPC::Debug: the `debug` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `Debug` IPC namespace category; each leaf holds
//!   one nameless `Const` naming its exact wire string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

pub mod Add_Breakpoints;
pub mod As_Debug_Source_URI;
pub mod Get_Breakpoints;
pub mod Get_Sessions;
pub mod Remove_Breakpoints;
pub mod Start_Debugging;
pub mod Stop_Debugging;
