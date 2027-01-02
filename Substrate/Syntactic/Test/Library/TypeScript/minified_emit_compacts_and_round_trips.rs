//! # Syntactic::Test::Library::TypeScript::minified_emit_compacts_and_round_trips: `Emit::Program::Minified::Fn` MUST print a parsed program without newlines, shorter than the normal emitter, and the compact text MUST parse back without
//!
//! ## Contract
//!
//! - `Emit::Program::Minified::Fn` MUST print a parsed program without
//!   newlines, shorter than the normal emitter, and the compact text MUST parse
//!   back without diagnostics.

#[test]
fn Fn() {
	let Allocator = Allocator::default();

	let Source = "function f() {\n\treturn 1 + 2;\n}\n";

	let Parsed = Parse::Fn::Fn(&Allocator, Source, oxc_span::SourceType::mjs());

	assert!(Parse::Diagnostics::Fn(&Parsed).is_empty());

	let Minified = Emit::Program::Minified::Fn(&Parsed.program);

	let Normal = Emit::Program::Fn(&Parsed.program);

	assert!(!Minified.contains('\n'), "minified output: {Minified}");

	assert!(
		Minified.len() < Normal.len(),
		"minified {Minified:?} must be shorter than {Normal:?}"
	);

	let Second = Allocator::default();

	let Reparsed =
		Parse::Fn::Fn(&Second, &Minified, oxc_span::SourceType::mjs());

	assert!(
		Parse::Diagnostics::Fn(&Reparsed).is_empty(),
		"minified output must parse: {Minified}"
	);
}

use oxc_allocator::Allocator;
use Syntactic::TypeScript::{Emit, Parse};
