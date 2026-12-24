//! # Syntactic::TypeScript::Parse::Fn: Fn

	/// Parse one source text with the given source type.
	pub fn Fn<'a>(
		Allocator:&'a Allocator,

		Text:&'a str,

		Kind:OxcSourceType,
	) -> ParserReturn<'a> {
		Parser::new(Allocator, Text, Kind).parse()
	}

use oxc_allocator::Allocator;
use oxc_parser::{Parser, ParserReturn};
use oxc_span::SourceType as OxcSourceType;
