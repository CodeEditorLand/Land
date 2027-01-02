//! # Hosted::Platform::Process::Native::Windows: Windows job, observation, liveness, termination and listener helpers
//!
//! ## Contract
//!
//! - `Attach::Fn`, `Close_Handle::Fn`, `Terminate_Job::Fn`, `Last_Error::Fn`:
//!   create, configure and assign a kill-on-close Job Object to a PID (the
//!   retained job handle is owned by `Ownership::Lease::Struct`), close raw
//!   handles, terminate every process in the job and read the last error.
//! - `Observe::Fn`, `Image_Path::Fn`, `Command_Line::Fn`,
//!   `Creation_Time::Fn`, `Current_Created_At::Fn`: `OpenProcess`,
//!   `QueryFullProcessImageNameW`, `NtQueryInformationProcess` command-line
//!   information and `GetProcessTimes` identity snapshots.
//! - `Process_Rows::Fn`, `Terminate_Tree::Fn`, `Terminate_PID::Fn`: snapshot
//!   `(PID, Parent_PID)` rows with `CreateToolhelp32Snapshot` and terminate every
//!   descendant and finally the root via `TerminateProcess`.
//! - `Is_Alive::Fn`: `OpenProcess` plus a zero-timeout wait, treating
//!   `ERROR_ACCESS_DENIED` as alive.
//! - `Listener_PIDs::Fn`, `TCP_Rows::Fn`: listening TCP sockets from the IPv4
//!   and IPv6 `TCP_TABLE_OWNER_PID_LISTENER` owner tables.
//! - `Constants` and `Types` hold the Windows SDK constants and `#[repr(C)]`
//!   layouts; `Kernel32`, `Ntdll` and `Iphlpapi` hold the linked foreign
//!   declarations.
//!
//! ## Limits
//!
//! - `Terminate_Tree` cannot enumerate a process tree that no longer has a live
//!   parent link, and `CreateToolhelp32Snapshot` is a snapshot: processes
//!   spawned after it are not included.
//! - `Observe` cannot verify protected processes or processes whose command
//!   line/creation time is unreadable; those are `Unverified` and never
//!   terminated.
//!
//! Schema index: this file declares its children; each child owns one Windows
//! helper, SDK constant or SDK layout.

pub mod Attach;

pub mod Close_Handle;

pub mod Command_Line;

pub mod Constants;

pub mod Creation_Time;

pub mod Current_Created_At;

pub mod Image_Path;

pub mod Iphlpapi;

pub mod Is_Alive;

pub mod Kernel32;

pub mod Last_Error;

pub mod Listener_PIDs;

pub mod Ntdll;

pub mod Observe;

pub mod Process_Rows;

pub mod TCP_Rows;

pub mod Terminate_Job;

pub mod Terminate_PID;

pub mod Terminate_Tree;

pub mod Types;
