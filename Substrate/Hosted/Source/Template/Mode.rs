//! # Hosted::Template::Mode: escaping context for a rendered placeholder
//!
//! ## Contract
//!
//! - `TemplateModeEnum`: `Raw` inserts the value unchanged; `Rust` escapes a Rust
//!   string-literal body; `JSON` escapes a JSON string body.
//!
//! ## Limits
//!
//! - Modes escape string bodies only; surrounding quotes, field names and
//!   structure belong to the template.
//! - TypeScript/JavaScript string-literal and template-quasi escaping is owned
//!   by `Syntactic::TypeScript::Emit::{String, Template}` (OXC codegen); Hosted
//!   does not duplicate it. TypeScript generators compose `Raw` placeholders
//!   with those emitters (or build typed `Syntactic::TypeScript::Model`
//!   values).

/// Escaping context for substituted placeholder values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TemplateModeEnum {

	/// Insert the value unchanged.
	Raw,

	/// Escape a Rust string-literal body.
	Rust,

	/// Escape a JSON string body.
	JSON,
}
