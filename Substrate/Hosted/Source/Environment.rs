//! # Hosted::Environment: the one typed environment-variable registry and accessors
//!
//! ## Contract
//!
//! - `Registry`: the authored typed rows (`Row`: name, symbol, owner, kind,
//!   default, scope, allowed values, docs, read sites); `Rows()` and `Find`.
//! - `Read`: the only owner that reads the process environment
//!   (`std::env::var`/`var_os`/`vars`/`vars_os`); typed readers used by the
//!   generated accessors.
//! - `Render`: renders the typed Rust (`Typed.rs`) and TypeScript projections
//!   (`Element/Common/TypeScript/Generated/EnvironmentRegistry.ts`, the
//!   `EnvironmentRegistry/Reader.ts` generic read/write helpers and per-owner
//!   modules) from `Registry::Rows()`.
//! - `Typed`: generated Rust accessors; edit the registry row, never this file.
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

#[cfg(not(target_family = "wasm"))]
pub mod Toolchain;
