//! # Eliminate::Stage::TypeScript::Entry::Parses: whether the text parses under the file's language

/// Whether the text parses under the file's language.
pub(in crate::Stage::TypeScript) fn Fn(Source:&str, FilePath:&str) -> bool {

	match super::LanguageOf::Fn(FilePath) {
		Ok(Language) => {
			Syntactic::TypeScript::Parse::Fn::Fn(
				&Allocator::default(),

				Source,

				Language,
			)
			.diagnostics
			.is_empty()
		},

		Err(_) => false,
	}
}

use Syntactic::TypeScript::Oxc::Allocator;
