//! # Style::Keys::Rule::Is_Script: whether a path is a script
//!
//! ## Contract
//!
//! - `Fn(Path:&Path) -> bool` MUST report whether the path has a script
//!   extension (`ts`, `tsx`, `mts`, `cts`, `js`, `jsx`, `mjs`, `cjs`).
//!
//! ## Limits
//!
//! - Delegates to `Syntactic::TypeScript::SourceType::Fn::Fn`.

/// Whether the path is a script this pass reads.
pub fn Fn(Path: &Path) -> bool {
	Syntactic::TypeScript::SourceType::Fn::Fn(Path).is_some()
}

use std::path::Path;
