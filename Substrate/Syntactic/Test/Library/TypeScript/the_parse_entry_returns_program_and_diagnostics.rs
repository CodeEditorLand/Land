//! # Syntactic::Test::Library::the_parse_entry_returns_program_and_diagnostics

use std::path::Path;

use crate::Support::Walk::Fn as Walk;

#[test]
fn Fn() {
	use oxc_allocator::Allocator;
	use Syntactic::TypeScript::Parse;

	let Allocator = Allocator::default();

	let Good =
		Parse::Fn::Fn(&Allocator, "const A = 1;\n", oxc_span::SourceType::ts());

	assert!(Parse::Diagnostics::Fn(&Good).is_empty());

	assert_eq!(Good.program.body.len(), 1);

	let Allocator = Allocator::default();

	let Bad = Parse::Fn::Fn(&Allocator, "const = ;\n", oxc_span::SourceType::ts());

	assert!(!Parse::Diagnostics::Fn(&Bad).is_empty());
}
