//! # Hosted::ExtensionCompatibility::TargetPlatform: VS Code target-platform spelling, host detection and compatibility
//!
//! ## Contract
//!
//! - `Current_Target_Platform::Fn() -> String`: the host platform in VS Code's
//!   `TargetPlatform` spelling, derived from compile-time
//!   `Hosted::Platform::{OS, Arch}`.
//! - `Is_Safe_Registry_Segment::Fn(&str) -> bool`: one safe registry path
//!   segment (non-empty, not a dot segment, ASCII alphanumerics plus `-_.+`, at
//!   most 128 bytes).
//! - `Preferred_Platform::Fn(Wanted) -> String`: a requested target platform
//!   normalised to lowercase; empty, `undefined`, `unknown` or unsafe values
//!   fall back to the host platform.
//! - `Platform_Rank::Fn(Platform, Wanted) -> u8`: exact match first, universal
//!   or empty second, other platforms last.
//! - `Normalize_Target_Platform::Fn(Raw) -> Option<String>`: lower-case
//!   spelling; `universal`, `undefined`, `unknown`, empty or unsafe values are
//!   universal (`None`).
//! - `Target_Platform_Compatible::Fn(Extension, Host) -> Compatibility`: mirror
//!   VS Code's `isTargetPlatformCompatible` for the single-platform case.
//! - `Target_Platform_From_Manifest::Fn`, `Target_Platform_From_Folder::Fn` and
//!   `Target_Platform_From_File_Name::Fn`: the platform stamped in a manifest,
//!   encoded in an extension folder name or encoded in a VSIX file name stem.
//!
//! ## Limits
//!
//! - Pure value evaluation; filesystem and archive access stay with the
//!   installers and scanners that call these helpers.

pub mod Current_Target_Platform;

pub mod Is_Safe_Registry_Segment;

pub mod Normalize_Target_Platform;

pub mod Platform_Rank;

pub mod Preferred_Platform;

pub mod Target_Platform_Compatible;

pub mod Target_Platform_From_File_Name;

pub mod Target_Platform_From_Folder;

pub mod Target_Platform_From_Manifest;
