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

#[path = "Process/Get_Arch.rs"]
pub mod Get_Arch;

#[path = "Process/Get_CPU_Info.rs"]
pub mod Get_CPU_Info;

#[path = "Process/Get_Exec_Path.rs"]
pub mod Get_Exec_Path;

#[path = "Process/Get_Memory_Info.rs"]
pub mod Get_Memory_Info;

#[path = "Process/Get_PID.rs"]
pub mod Get_PID;

#[path = "Process/Get_Platform.rs"]
pub mod Get_Platform;
