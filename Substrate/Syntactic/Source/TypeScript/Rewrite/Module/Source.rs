//! # Syntactic::TypeScript::Rewrite::Module::Source: literal module specifiers

/// Replace every static `import`/`export ... from` source equal to `From`.
///
/// # Errors
///
/// Returns `Fault::Parse` for syntax diagnostics, `Fault::Missing` when no
/// static declaration names `From`, or `Fault::Refusal` when the edits
/// overlap or drift.
pub fn Fn(
	Source: &str,

	FilePath: &str,

	From: &str,

	To: &str,
) -> Result<String, Fault> {
	let From = From.to_string();

	let To = To.to_string();

	let Text = Source.to_string();

	crate::TypeScript::Rewrite::Fn::Fn(
		Source,
		FilePath,
		move |Program, Edits| {
			let mut Collector =
				Collector { From: From.clone(), Spans: Vec::new() };

			Traverse::Fn(Program, &mut Collector);

			if Collector.Spans.is_empty() {
				return Err(Fault::Missing(format!(
					"module source `{}`",
					Collector.From
				)));
			}

			for Span in Collector.Spans {
				let Original = Text
					.get(Span.start as usize..Span.end as usize)
					.unwrap_or_default();

				let Single = Original.starts_with('\'');

				let Literal = Emit::String::Quote::Fn(&To, Single);

				Edits.Replace(Span, Literal)?;
			}

			Ok(())
		},
	)
}

/// The module-source literal spans one walk found.
struct Collector {
	From: String,

	Spans: Vec<Span>,
}

impl<'a> Visit<'a> for Collector {
	fn visit_import_declaration(&mut self, It: &ImportDeclaration<'a>) {
		if It.source.value.as_str() == Some(self.From.as_str()) {
			self.Spans.push(It.source.span);
		}

		walk::walk_import_declaration(self, It);
	}

	fn visit_export_from_declaration(
		&mut self,

		It: &ExportFromDeclaration<'a>,
	) {
		if It.source.value.as_str() == Some(self.From.as_str()) {
			self.Spans.push(It.source.span);
		}

		walk::walk_export_from_declaration(self, It);
	}

	fn visit_export_all_declaration(&mut self, It: &ExportAllDeclaration<'a>) {
		if It.source.value.as_str() == Some(self.From.as_str()) {
			self.Spans.push(It.source.span);
		}

		walk::walk_export_all_declaration(self, It);
	}
}

use oxc_ast::ast::{
	ExportAllDeclaration,
	ExportFromDeclaration,
	ImportDeclaration,
};
use oxc_span::Span;

use crate::TypeScript::{
	Emit,
	Rewrite::Fault::RewriteFaultEnum as Fault,
	Traverse::{self, Visit, walk},
};
