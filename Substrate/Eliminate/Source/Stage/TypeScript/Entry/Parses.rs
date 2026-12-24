//! # Eliminate::Stage::TypeScript::Entry::Parses: whether the text parses under the file's language

use oxc_allocator::Allocator;

/// Whether the text parses under the file's language.
pub(in crate::Stage::TypeScript) fn Fn(Source:&str, FilePath:&str) -> bool {
	match super::LanguageOf::Fn(FilePath) {
		Ok(Language) => {
			let Allocator = Allocator::default();

			Syntactic::TypeScript::Parse::Fn::Fn(
				&Allocator,
				Source,
				Language,
			)
				.diagnostics
				.is_empty()
		},

		Err(_) => false,
	}
}
