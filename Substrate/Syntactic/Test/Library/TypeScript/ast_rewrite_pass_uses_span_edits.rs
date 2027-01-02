//! # Syntactic::Test::Library::ast_rewrite_pass_uses_span_edits: ast rewrite pass uses span edits

#[test]
fn Fn() {
	let Source = "const A = 1;\nconst B = 2;\n";

	let Next = Rewrite::Fn::Fn(Source, "entry.js", |Program, Edits| {
		struct Collector {
			Spans: Vec<Span>,
		}

		impl<'a> Visit<'a> for Collector {
			fn visit_numeric_literal(&mut self, It: &NumericLiteral<'a>) {
				if It.value == 1.0 {
					self.Spans.push(It.span);
				}

				walk::walk_numeric_literal(self, It);
			}
		}

		let mut Collector = Collector { Spans: Vec::new() };

		Traverse::Fn(Program, &mut Collector);

		for Span in Collector.Spans {
			Edits.Replace(Span, "10")?;
		}

		Ok(())
	})
	.expect("rewritten");

	assert_eq!(Next, "const A = 10;\nconst B = 2;\n");

	let Refused = Rewrite::Fn::Fn("const = ;", "entry.js", |_, _| {
		Ok::<(), Rewrite::Fault::RewriteFaultEnum>(())
	});

	assert!(matches!(Refused, Err(Rewrite::Fault::RewriteFaultEnum::Parse(_))));
}

use oxc_ast::ast::NumericLiteral;
use oxc_span::Span;
use Syntactic::TypeScript::{
	Rewrite,
	Traverse::{self, Visit, walk},
};
