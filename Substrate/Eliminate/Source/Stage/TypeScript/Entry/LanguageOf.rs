//! # Eliminate::Stage::TypeScript::Entry::LanguageOf: extension to source type

/// The source type a path's extension names, through the shared Syntactic
/// extension table, or a refusal.
pub(in crate::Stage::TypeScript) fn Fn(
	FilePath: &str,
) -> crate::Contract::Result::ContractResultType<SourceType> {
	Syntactic::TypeScript::SourceType::Fn::Fn(Path::new(FilePath)).ok_or_else(
		|| {
			crate::Contract::Error::ContractErrorEnum::Script {
				Path: FilePath.to_string(),

				Source: "unsupported extension".to_string(),
			}
		},
	)
}

use std::path::Path;

use Syntactic::TypeScript::Oxc::SourceType;
