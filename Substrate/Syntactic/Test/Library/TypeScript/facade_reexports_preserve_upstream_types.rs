//! # Syntactic::Test::Library::facade_reexports_preserve_upstream_types: the `TypeScript::Oxc` facade MUST re-export the upstream `Program`, `Allocator`, `Span`, `Context`, `StyleSheet` and `Diagnostic` types
//!
//! ## Contract
//!
//! - `TypeScript::Oxc::Ast::ast::Program`, `Oxc::Allocator`, `Oxc::Span`,
//!   `Oxc::Codegen::Context`, `Oxc::CSS::stylesheet::StyleSheet` and
//!   `Oxc::Tsrs::Ast::Diagnostic` MUST be the upstream types themselves, so a
//!   consumer that migrates its imports to the facade compiles unchanged.
//! - `TypeScript::Traverse::Fn` MUST run a `Traverse::Visit` implementation
//!   over the parsed program, and `Emit::Node::Fn` MUST print one node with the
//!   caller's `Context`.

#[test]
fn Fn() {
	// Type identity: these signatures only compile when the facade re-exports
	// are the upstream types, not look-alike wrappers.
	let Same_Program: fn(
		&Syntactic::TypeScript::Oxc::Ast::ast::Program<'_>,
	) -> usize = Takes_Upstream;

	let Allocator: Syntactic::TypeScript::Oxc::Allocator =
		oxc_allocator::Allocator::default();

	let Parsed = Parse::Fn::Fn(
		&Allocator,
		"const A = 1 + 2;\n",
		Syntactic::TypeScript::Oxc::SourceType::mjs(),
	);

	assert!(Parse::Diagnostics::Fn(&Parsed).is_empty());

	assert_eq!(Same_Program(&Parsed.program), 1);

	let mut Counter = Counter { Count: 0 };

	Traverse::Fn(&Parsed.program, &mut Counter);

	assert_eq!(Counter.Count, 2);

	let Printed = Emit::Node::Fn(
		&Parsed.program.body[0],
		Syntactic::TypeScript::Oxc::Codegen::Context::default()
			.with_typescript(),
	);

	assert_eq!(Printed.trim(), "const A = 1 + 2;");
}

fn Takes_Upstream(Program: &oxc_ast::ast::Program<'_>) -> usize {
	Program.body.len()
}

fn Same_CSS<'i>(
	Sheet: Syntactic::TypeScript::Oxc::CSS::stylesheet::StyleSheet<'i>,
) -> lightningcss::stylesheet::StyleSheet<'i> {
	Sheet
}

fn Same_Diagnostic(
	Diagnostic: Syntactic::TypeScript::Oxc::Tsrs::Ast::Diagnostic,
) -> tsrs_ast::Diagnostic {
	Diagnostic
}

struct Counter {
	Count: usize,
}

impl<'a> Visit<'a> for Counter {
	fn visit_numeric_literal(&mut self, It: &NumericLiteral<'a>) {
		self.Count += 1;

		walk::walk_numeric_literal(self, It);
	}
}

use Syntactic::TypeScript::{
	Emit,
	Oxc::Ast::ast::NumericLiteral,
	Parse,
	Traverse::{self, Visit, walk},
};
