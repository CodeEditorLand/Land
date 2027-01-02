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

#[path = "Debug/Add_Breakpoints.rs"]
pub mod Add_Breakpoints;

#[path = "Debug/As_Debug_Source_URI.rs"]
pub mod As_Debug_Source_URI;

#[path = "Debug/Get_Breakpoints.rs"]
pub mod Get_Breakpoints;

#[path = "Debug/Get_Sessions.rs"]
pub mod Get_Sessions;

#[path = "Debug/Remove_Breakpoints.rs"]
pub mod Remove_Breakpoints;

#[path = "Debug/Start_Debugging.rs"]
pub mod Start_Debugging;

#[path = "Debug/Stop_Debugging.rs"]
pub mod Stop_Debugging;
