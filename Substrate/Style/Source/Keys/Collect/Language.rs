//! # Style::Keys::Collect::Language: the script source type for a path
//!
//! ## Contract
//!
//! - `Fn(Path:&Path) -> Option<SourceType>` MUST return the source type a
//!   path's extension names, or `None` for a non-script.
//!
//! ## Limits
//!
//! - Delegates to `Syntactic::TypeScript::SourceType::Fn::Fn`.

pub(super) fn Fn(
	Path: &Path,
) -> Option<Syntactic::TypeScript::Oxc::SourceType> {
	Syntactic::TypeScript::SourceType::Fn::Fn(Path)
}

use std::path::Path;
