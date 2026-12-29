//! # Syntactic::TypeScript::Machine::Entry: the public machine entry points
//!
//! ## Contract
//!
//! - `Module::Fn`, `Module_At::Fn`, `Declare::Fn`, `Read::Fn`, `Run::Fn` and
//!   `Run_At::Fn` MUST be the free-function entry points over the `Machine`
//!   type; `Run`/`Run_At` type-check the rendered module through
//!   `Validate::Gate::Fn`.
//! - `Render::Fn` and `Render_Module::Fn` MUST be the render-only entries for a
//!   caller whose shared write stage type-checks the final emitted text at its
//!   real path (mechanism: same machine steps without `Validate::Gate::Fn`).
//!
//! ## Limits
//!
//! - Entry wrappers only; the state machine and renderers live in siblings.

pub mod Declare;

pub mod Module;

pub mod Module_At;

pub mod Read;

pub mod Render;

pub mod Render_Module;

pub mod Run;

pub mod Run_At;
