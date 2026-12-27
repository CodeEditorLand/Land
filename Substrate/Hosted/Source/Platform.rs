//! # Hosted::Platform: compile-time target identity and host primitives
//!
//! ## Contract
//!
//! - `Os::Const` MUST be the compile target's OS name in Rust's spelling
//!   (`windows`, `macos`, `linux`, ...).
//! - `Arch::Const` MUST be the compile target's architecture in Rust's
//!   spelling (`x86_64`, `aarch64`, `x86`, ...).
//! - `Is_Windows::Const`, `Is_MacOS::Const` and `Is_Linux::Const` MUST be
//!   compile-time booleans for the target OS.
//! - `Path_List_Separator::Const` MUST be `;` on Windows and `:` elsewhere;
//!   `Exe_Suffix::Const` MUST be `.exe` on Windows and empty elsewhere.
//!
//! ## Limits
//!
//! - No runtime OS probing: every value is fixed by the build target.
//! - Product naming schemes (update asset names, Node triples, VS Code target
//!   platforms) stay with their owners and derive from these constants.

pub mod Os;

pub mod Arch;

pub mod Is_Windows;

pub mod Is_MacOS;

pub mod Is_Linux;

pub mod Path_List_Separator;

pub mod Exe_Suffix;
