//! # Syntactic::TypeScript::Parse::Diagnostics: Diagnostics

	/// The diagnostics of one parse, one message per diagnostic.
	pub fn Fn(Return:&ParserReturn<'_>) -> Vec<String> {
		Return.diagnostics.iter().map(|Each| Each.to_string()).collect()
	}

use oxc_allocator::Allocator;
use oxc_parser::{Parser, ParserReturn};
use oxc_span::SourceType as OxcSourceType;
