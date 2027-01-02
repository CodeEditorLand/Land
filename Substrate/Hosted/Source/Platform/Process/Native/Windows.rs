//! # Hosted::Platform::Process::Native::Windows: Windows job, observation, liveness, termination and listener helpers
//!
//! ## Contract
//!
//! - `Attach::Fn`, `Close_Handle::Fn`, `Terminate_Job::Fn`, `Last_Error::Fn`:
//!   create, configure and assign a Job Object to a PID (kill-on-close plus the
//!   optional `Ownership::Limits` memory caps, hard CPU rate and
//!   die-on-unhandled-exception flag; the retained job handle is owned by
//!   `Ownership::Lease::Struct`), close raw handles, terminate every process in
//!   the job and read the last error.
//! - `Observe::Fn`, `Image_Path::Fn`, `Command_Line::Fn`, `Creation_Time::Fn`,
//!   `Current_Created_At::Fn`: `OpenProcess`, `QueryFullProcessImageNameW`,
//!   `NtQueryInformationProcess` command-line information and `GetProcessTimes`
//!   identity snapshots.
//! - `Process_Rows::Fn`, `Terminate_Tree::Fn`, `Terminate_PID::Fn`: snapshot
//!   `(PID, Parent_PID)` rows with `CreateToolhelp32Snapshot` and terminate
//!   every descendant and finally the root via `TerminateProcess`.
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

#[cfg(windows)]
pub mod Attach;

#[cfg(windows)]
pub mod Close_Handle;

#[cfg(windows)]
pub mod Command_Line;

#[cfg(windows)]
pub mod Constants;

#[cfg(windows)]
pub mod Creation_Time;

#[cfg(windows)]
pub mod Current_Created_At;

#[cfg(windows)]
pub mod Image_Path;

#[cfg(windows)]
pub mod Iphlpapi;

#[cfg(windows)]
pub mod Is_Alive;

#[cfg(windows)]
pub mod Kernel32;

#[cfg(windows)]
pub mod Last_Error;

#[cfg(windows)]
pub mod Listener_PIDs;

#[cfg(windows)]
pub mod Ntdll;

#[cfg(windows)]
pub mod Observe;

#[cfg(windows)]
pub mod Process_Rows;

#[cfg(windows)]
pub mod TCP_Rows;

#[cfg(windows)]
pub mod Terminate_Job;

#[cfg(windows)]
pub mod Terminate_PID;

#[cfg(windows)]
pub mod Terminate_Tree;

#[cfg(windows)]
pub mod Types;
