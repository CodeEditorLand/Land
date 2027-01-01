//! # Syntactic::TypeScript::Parse::Diagnostics: Diagnostics

/// The diagnostics of one parse, one message per diagnostic.
///
/// The structured form is `Parse::Report::Fn`; this keeps the historical
/// string projection for callers that only need messages.
pub fn Fn(Return:&ParserReturn<'_>) -> Vec<String> {

	crate::TypeScript::Parse::Report::Fn(Return)
		.into_iter()
		.map(|Each| Each.Body.Message)
		.collect()
}

use oxc_allocator::Allocator;

use oxc_parser::{Parser, ParserReturn};

use oxc_span::SourceType as OxcSourceType;
