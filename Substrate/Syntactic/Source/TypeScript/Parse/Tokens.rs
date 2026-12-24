//! # Syntactic::TypeScript::Parse::Tokens: Tokens

	/// Parse one source text with the lexed token stream collected.
	///
	/// The blank-line pass reads delimiters, string/template spans and comments
	/// from the token stream and program, so it asks for the same parser with
	/// tokens enabled instead of carrying a hand scanner.
	pub fn Fn<'a>(
		Allocator:&'a Allocator,

		Text:&'a str,

		Kind:OxcSourceType,
	) -> ParserReturn<'a> {
		Parser::new(Allocator, Text, Kind)
			.with_config(oxc_parser::config::TokensParserConfig)
			.parse()
	}

use oxc_allocator::Allocator;
use oxc_parser::{Parser, ParserReturn};
use oxc_span::SourceType as OxcSourceType;
