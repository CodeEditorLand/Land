//! # Syntactic::Test::Library::TypeScript::rewritten_output_parses_and_is_not_rewritten_twice: rewritten sources MUST parse back through OXC with no diagnostics, and a second rewrite of the same target MUST refuse as `Fault::Missing` because the first
//!
//! ## Contract
//!
//! - Rewritten sources MUST parse back through OXC with no diagnostics, and a
//!   second rewrite of the same target MUST refuse as `Fault::Missing` because
//!   the first rewrite already replaced the only matching node.

#[test]
fn Fn() {
	let Imported = "const result = await import(workbenchURL);\n";

	let First = Rewrite::Import_Call::Fn(
		Imported,
		"entry.js",
		"workbenchURL",
		"../main.js",
	)
	.expect("import rewritten");

	let Allocator = Allocator::default();

	let Parsed = Parse::Fn::Fn(&Allocator, &First, oxc_span::SourceType::mjs());

	assert!(
		Parse::Diagnostics::Fn(&Parsed).is_empty(),
		"rewritten import must parse: {First}"
	);

	assert!(
		Rewrite::Import_Call::Fn(
			&First,
			"entry.js",
			"workbenchURL",
			"../main.js"
		)
		.is_err(),
		"the placeholder is gone after the first rewrite"
	);

	let Module = "import { A } from './a.js';\n";

	let Rewritten =
		Rewrite::Module::Source::Fn(Module, "entry.js", "./a.js", "./b.js")
			.expect("module source rewritten");

	let Second = Allocator::default();

	let Parsed =
		Parse::Fn::Fn(&Second, &Rewritten, oxc_span::SourceType::mjs());

	assert!(
		Parse::Diagnostics::Fn(&Parsed).is_empty(),
		"rewritten module must parse: {Rewritten}"
	);

	assert!(
		Rewrite::Module::Source::Fn(&Rewritten, "entry.js", "./a.js", "./b.js")
			.is_err(),
		"the old module source is gone after the first rewrite"
	);

	let Calls = "const x = register('a', 1);\n";

	let Argument =
		Rewrite::Call::Argument::Fn(Calls, "entry.js", "register", 1, "2")
			.expect("argument rewritten");

	let Third = Allocator::default();

	let Parsed = Parse::Fn::Fn(&Third, &Argument, oxc_span::SourceType::mjs());

	assert!(
		Parse::Diagnostics::Fn(&Parsed).is_empty(),
		"rewritten call argument must parse: {Argument}"
	);
}

use oxc_allocator::Allocator;
use Syntactic::TypeScript::{Parse, Rewrite};
