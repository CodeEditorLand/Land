//! # Syntactic::TypeScript::Parse::File: File

	/// Parse one source text with the source type its file path names.
	///
	/// An unknown extension keeps the historical Rest/Maintain fallback:
	/// unambiguous JavaScript.
	pub fn Fn<'a>(
		Allocator:&'a Allocator,

		Text:&'a str,

		FilePath:&str,
	) -> ParserReturn<'a> {
		let Kind = crate::TypeScript::SourceType::Fn::Fn(std::path::Path::new(FilePath))
			.unwrap_or_else(OxcSourceType::unambiguous);

		crate::TypeScript::Parse::Fn::Fn(Allocator, Text, Kind)
	}

use oxc_allocator::Allocator;
use oxc_parser::{Parser, ParserReturn};
use oxc_span::SourceType as OxcSourceType;
