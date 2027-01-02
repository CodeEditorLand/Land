//! # Hosted::Environment: the one typed environment-variable registry and accessors
//!
//! ## Contract
//!
//! - `Registry`: the authored typed rows (`Row`: name, symbol, owner, kind,
//!   default, scope, allowed values, docs, read sites); `Rows()` and `Find`.
//! - `Vocabulary`: the one typed vocabulary of environment-variable names:
//!   `Class` (`Registry`/`External`/`Derived`/`Unknown`), `External_Rows()`
//!   (the land-config inventory rows), `Derived_Rows()` (build-computed overlay
//!   keys), `Classify`/`Known` and `Validate`.
//! - `Read`: the only owner that reads the process environment
//!   (`std::env::var`/`var_os`/`vars`/`vars_os`); typed readers used by the
//!   generated accessors.
//! - `Render`: renders the typed Rust (`Typed.rs`) and TypeScript projections
//!   (`Element/Common/TypeScript/Generated/EnvironmentRegistry.ts`, the
//!   `EnvironmentRegistry/Reader.ts` generic read/write helpers and per-owner
//!   modules) from `Registry::Rows()`.
//! - `Typed`: generated Rust accessors; edit the registry row, never this file.
//! - `Baked`: the one resolver for immutable build-baked environment snapshots
//!   (`Snapshot::Get/Rows/Tiers/Resolve/Expand`); a consuming crate binds its
//!   build-script-generated `ALL` rows with `Snapshot::New`.
//! - `Home`: the one user-home root resolver (`Platform`, `Fn`, `Env_String`,
//!   `Env_OS`, `Path_OS`) built on `Read`; product leaves stay with
//!   `Common::Profile::Layout::Home`.
//! - `Toolchain`: the one typed toolchain descriptor, executable search,
//!   capability probe and resolution owner; every override name is a `Registry`
//!   row and every probe reads through `Read`.
//!
//! ## Limits
//!
//! - Process reads and the generated TypeScript `process.env` read/write
//!   helpers only; compile-time `env!`/`option_env!` and Wind `import.meta.env`
//!   build defines are owned by their build/defines owners.
//! - Reading the environment is not cached; each accessor reads on call.
//!
//! Schema index: `Environment` declares the environment-variable registry and
//! accessor children and owns no definition of its own.

pub mod Read;

pub mod Registry;

pub mod Render;

pub mod Typed;

pub mod Vocabulary;

pub mod Baked;

pub mod Home;

#[cfg(not(target_family = "wasm"))]
pub mod Toolchain;
