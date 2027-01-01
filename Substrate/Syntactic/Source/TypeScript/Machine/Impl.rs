//! # Syntactic::TypeScript::Machine::Impl: inherent methods of the machine
//!
//! ## Contract
//!
//! - Each method file holds one `impl Machine::TypeScriptMachine` method: `Read`,
//!   `Compose`, `Validate`, `Render`, `Diff`, `Commit`, `Module`, `Module_At`,
//!   `Render_Module`, `Declare` and `Round_Trip`.
//!
//! ## Limits
//!
//! - Methods only; the type declaration lives in `Machine.rs`.
//!
//! ## Categories
//!
//! - `Analysis` groups `Read`, `Compose`, `Validate`, `Diff` and `Round_Trip`.
//! - `Emission` groups `Render`, `Commit`, `Module`, `Module_At`,
//!   `Render_Module` and `Declare`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Impl::<Child>`) remains valid.

pub mod Analysis;

pub mod Emission;

pub use Analysis::*;

pub use Emission::*;
