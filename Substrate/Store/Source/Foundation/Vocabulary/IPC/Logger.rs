//! # Store::Foundation::Vocabulary::IPC::Logger: the `logger` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `Logger` IPC namespace category; each leaf
//!   holds one nameless `Const` naming its exact wire string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

pub mod Create_Logger;
pub mod Critical;
pub mod Debug;
pub mod Deregister_Logger;
pub mod Error;
pub mod Flush;
pub mod Get_Level;
pub mod Get_Registered_Loggers;
pub mod Info;
pub mod Log;
pub mod Register_Logger;
pub mod Set_Level;
pub mod Set_Visibility;
pub mod Trace;
pub mod Warn;
