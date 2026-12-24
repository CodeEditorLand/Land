//! # Syntactic::TypeScript::Read: one TypeScript file summarised
//!
//! ## Contract
//!
//! - `Fn::Fn` MUST parse one TypeScript or JavaScript file with OXC, trying
//!   `ts()` first and `tsx()` second, and return declarations and imports in
//!   one `Summary::Type::Struct`.
//! - A file with parse errors MUST be refused; no silent reinterpretation.
//!
//! ## Limits
//!
//! - One parser shared by every Element; no hand scan.

pub mod Collect;

pub mod Fn;

pub mod Push;

pub mod Record;
