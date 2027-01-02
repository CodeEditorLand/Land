//! # Store::Foundation::Vocabulary::IPC::Process: the `process` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `Process` IPC namespace category; each leaf
//!   holds one nameless `Const` naming its exact wire string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

pub mod Get_Arch;
pub mod Get_CPU_Info;
pub mod Get_Exec_Path;
pub mod Get_Memory_Info;
pub mod Get_PID;
pub mod Get_Platform;
