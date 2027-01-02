//! # Hosted::Platform: compile-time target identity and host primitives
//!
//! ## Contract
//!
//! - `OS::Const` MUST be the compile target's OS name in Rust's spelling
//!   (`windows`, `macos`, `linux`, ...).
//! - `Arch::Const` MUST be the compile target's architecture in Rust's spelling
//!   (`x86_64`, `aarch64`, `x86`, ...).
//! - `Is_Windows::Const`, `Is_MacOS::Const` and `Is_Linux::Const` MUST be
//!   compile-time booleans for the target OS.
//! - `Path_List_Separator::Const` MUST be `;` on Windows and `:` elsewhere;
//!   `Exe_Suffix::Const` MUST be `.exe` on Windows and empty elsewhere.
//! - `Target::{Row, Const, Find, Triple}`: the one supported platform table
//!   (compile-time OS/architecture names, Tauri target triple, human name and
//!   release support flag) and the triple mapping; `Triple` keeps the generic
//!   `{Arch}-{OS}` mapping for an unknown pair.
//! - `Node::{Executable, Installed, Select_Vendored, Version_Key}`: the one
//!   SideCar-vendored Node runtime layout and highest-version scanner shared by
//!   Maintain's `BuildTarget` and SideCar's Serve launcher.
//! - `Path_Key::{Fn, Same}`: one canonical comparison key for local paths (real
//!   path for existing paths, longest existing ancestor for missing paths, `/`
//!   separators, no Windows verbatim prefix, target case folding).
//! - `Retry_Lock::{Fn, Write, Rename, Is_Transient, Policy}`: bounded,
//!   deterministic retry for transient sharing/mapping/busy filesystem locks
//!   (`Default`: 13 attempts, 25 ms initial, 200 ms maximum).
//! - `Replace::{Fn, Write}`: atomic replace through a sibling temporary file
//!   with the bounded lock retry on write and rename.
//! - `Release_Directory::{Read, Release, Remove}`: close a directory listing
//!   handle before removal, move the process current directory out of a tree
//!   being removed, and remove a tree under the bounded lock retry.
//! - `Resolve_Alias::{Fn, Same}`: OS real-path resolution for existing paths
//!   (junctions, symlinks, short names, drive-letter casing) with a safe
//!   Windows verbatim prefix simplification.
//! - `Process::{Ownership, Verify, Sweep, Native, Supervisor, Usage}`: the one
//!   owner for long-lived child process ownership (Windows kill-on-close Job
//!   Object with retained handle, Unix process-group termination), verified
//!   stale-owner sweep (image, command-line and creation-time match; never a
//!   blind port kill), named lease registry and panic/exit release hooks.
//!   `Ownership::{Policy, Lease, Registry, Install_Exit_Hook}` own leases;
//!   `Verify::{Expected, Observed, Verdict, Classify}` own the pure
//!   verified-owner classification; `Sweep::{Sweep_Listener, Listener_PIDs,
//!   Sweep_Report}` own listener discovery and verified sweep;
//!   `Native::{Observe, Is_Alive, Terminate_Tree, Current_Created_At}` own the
//!   OS-facing probes and tree termination.
//! - `Memory::Available_Bytes()`: one host available-physical-memory snapshot
//!   (Windows `GlobalMemoryStatusEx`, Unix `sysconf(_SC_AVPHYS_PAGES)`), or
//!   `None` when the platform cannot answer. Sizing policy belongs to
//!   `Hosted::Execution::Worker`, not here.
//!
//! ## Limits
//!
//! - Target identity is fixed by the build target; `Process` and `Memory` are
//!   the only runtime OS probes and return safe fallbacks when the OS refuses.
//! - Product naming schemes (update asset names, VS Code target platforms) stay
//!   with their owners and derive from these constants.
//! - The runtime compatibility helpers are synchronous and filesystem-local;
//!   they do not replace `File::Writes::Transaction` rollback journals or the redb
//!   store lock retry in `Tabular::Storage::Open::Lock::Retry`.

pub mod OS;

pub mod Arch;

pub mod Is_Windows;

pub mod Is_MacOS;

pub mod Is_Linux;

pub mod Path_List_Separator;

pub mod Exe_Suffix;

pub mod Target;

pub mod Node;

pub mod Path_Key;

pub mod Retry_Lock;

pub mod Replace;

pub mod Release_Directory;

pub mod Resolve_Alias;

pub mod Process;

pub mod Memory;
