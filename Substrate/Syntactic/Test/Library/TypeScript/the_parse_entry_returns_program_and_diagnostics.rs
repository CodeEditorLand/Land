//! # Syntactic::Test::Library::the_parse_entry_returns_program_and_diagnostics: the parse entry returns program and diagnostics

#[test]
fn Fn() {
	let Allocator = Allocator::default();

	let Good =
		Parse::Fn::Fn(&Allocator, "const A = 1;\n", oxc_span::SourceType::ts());

	assert!(Parse::Diagnostics::Fn(&Good).is_empty());

	assert_eq!(Good.program.body.len(), 1);

	assert!(
		!Parse::Diagnostics::Fn(&Parse::Fn::Fn(
			&Allocator::default(),
			"const = ;\n",
			oxc_span::SourceType::ts()
		))
		.is_empty()
	);

	use oxc_allocator::Allocator;
	use Syntactic::TypeScript::Parse;
}

use std::path::Path;

use crate::Support::Walk::Fn as Walk;
