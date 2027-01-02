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

#[path = "Logger/Create_Logger.rs"]
pub mod Create_Logger;

#[path = "Logger/Critical.rs"]
pub mod Critical;

#[path = "Logger/Debug.rs"]
pub mod Debug;

#[path = "Logger/Deregister_Logger.rs"]
pub mod Deregister_Logger;

#[path = "Logger/Error.rs"]
pub mod Error;

#[path = "Logger/Flush.rs"]
pub mod Flush;

#[path = "Logger/Get_Level.rs"]
pub mod Get_Level;

#[path = "Logger/Get_Registered_Loggers.rs"]
pub mod Get_Registered_Loggers;

#[path = "Logger/Info.rs"]
pub mod Info;

#[path = "Logger/Log.rs"]
pub mod Log;

#[path = "Logger/Register_Logger.rs"]
pub mod Register_Logger;

#[path = "Logger/Set_Level.rs"]
pub mod Set_Level;

#[path = "Logger/Set_Visibility.rs"]
pub mod Set_Visibility;

#[path = "Logger/Trace.rs"]
pub mod Trace;

#[path = "Logger/Warn.rs"]
pub mod Warn;
