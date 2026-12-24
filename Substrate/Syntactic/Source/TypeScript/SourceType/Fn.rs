//! # Syntactic::TypeScript::SourceType::Fn: Fn

use oxc_span::SourceType as OxcSourceType;

use crate::TypeScript::SourceType::From_Extension::Fn as From_Extension;

	/// The source type a path's extension names, or `None` for a non-script.
	pub fn Fn(Path:&std::path::Path) -> Option<OxcSourceType> {
		From_Extension(
			Path.extension().and_then(|Each| Each.to_str()).unwrap_or(""),
		)
	}
