//! # Eliminate::Stage::TypeScript::Entry::LanguageOf: extension to source type

use std::path::Path;

use oxc_span::SourceType;

/// The source type a path's extension names, through the shared Syntactic
/// extension table, or a refusal.
pub(in crate::Stage::TypeScript) fn Fn(
	FilePath:&str,
) -> crate::Contract::Result::Type<SourceType> {
	Syntactic::TypeScript::SourceType::Fn::Fn(Path::new(FilePath))
		.ok_or_else(
		|| {
			crate::Contract::Error::Enum::Script {
				Path:FilePath.to_string(),

				Source:"unsupported extension".to_string(),
			}
		},
	)
}
