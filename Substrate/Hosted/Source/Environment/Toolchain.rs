//! # Hosted::Environment::Toolchain: the one typed toolchain descriptor, probe and resolution owner
//!
//! ## Contract
//!
//! - `Tool`: the closed set of tools the build toolchain resolves: cargo,
//!   rustc, rustdoc, node, npm, pnpm, linker, protoc, Tauri CLI, MSVC and LLVM.
//! - `Table`: one authored `Descriptor` per tool: program, alternates,
//!   environment overrides, version overrides, probe arguments and capability
//!   kind; every override name MUST exist in `Environment::Registry::Rows()`.
//! - `Search`: the one executable lookup over `PATH` and `PATHEXT` using
//!   `Environment::Read` (never a raw process read).
//! - `Resolve`: `Fn`, `Probe`, `Version_Text`, `Version_Line`, `Program`,
//!   `Program_Path` and `Has`; capability probes run through `Hosted::Process`
//!   with one total deadline.
//! - `Requirement`: `Any`, `Exact`, `Minimum` and `Channel`; satisfaction is a
//!   pure function of the observed version text.
//! - `Requirement::Node_Minimum` is the one runtime Node warning floor
//!   (`Minimum("20")`, `Require` override); build requirements stay with
//!   `Maintain::Dependency::Toolchain`.
//! - `Diagnostic`: typed codes (`toolchain.executable.missing`,
//!   `toolchain.probe.failed`, `toolchain.version.mismatch`,
//!   `toolchain.override.invalid`) with `Hosted::Diagnostic::Severity`.
//! - `MUST` read environment overrides through `Environment::Read`; the
//!   registry owns the names.
//! - `MUST NOT` own required versions: `Maintain::Dependency::Toolchain` maps
//!   the pinned `Dependency::Manifest` rows into `Requirement` values and
//!   publishes them through the Build Plan.
//!
//! ## Limits
//!
//! - Native targets only (`Process` and `Time::Cancellation` are native-only).
//! - Version parsing reads the first version-like token; it does not compare
//!   build metadata or semver ranges.
//! - Presence-only tools (`Linker`, `MSVC`) report whether an executable
//!   exists, not a version.

pub mod Descriptor;

pub mod Diagnostic;

pub mod Requirement;

pub mod Resolution;

pub mod Resolve;

pub mod Search;

pub mod Table;

pub mod Tool;

pub mod Version;
