//! # Syntactic::TypeScript::Machine::Contract: machine lifecycle values
//!
//! ## Contract
//!
//! - `State::Enum` is the explicit `Read` -> `Compose` -> `Validate` ->
//!   `Render` -> `Diff` -> `Commit`/`Check` lifecycle; `Commit::Struct` is the
//!   effect intent a commit returns.
//!
//! ## Limits
//!
//! - Plain values; the machine owns transitions and never writes a file.

pub mod Commit;

pub mod State;
