//! # Syntactic::TypeScript::Read::Fn: Fn

/// Parse one TypeScript or JavaScript file.
pub fn Fn(Text:&str) -> Result<Summary::Type::Struct, Fault> {
	// `ts()` first: it reads `<T>value` as a type assertion. A file that fails
	// there may be JSX, where `<T>` opens an element - so the second attempt is
	// deliberate and named, not a fallback hidden in a loop.
	let Parsed = {
		let Allocator = Allocator::default();

		let First = Parse::Fn::Fn(&Allocator, Text, OxcSourceType::ts());

		if !First.diagnostics.has_errors() {
			Collect(&First.program.body, Text)
		} else {
			let Allocator = Allocator::default();

			let Second = Parse::Fn::Fn(&Allocator, Text, OxcSourceType::tsx());

			if Second.diagnostics.has_errors() {
				return Err(Fault::Parse(format!(
					"{} diagnostic(s), first: {:?}",
					Second.diagnostics.len(),
					Second
						.diagnostics
						.iter()
						.next()
						.map(|Each| Each.message.to_string())
				)));
			}

			Collect(&Second.program.body, Text)
		}
	};

	Ok(Parsed)
}

use oxc_allocator::Allocator;
use oxc_ast::ast::{Declaration, Statement};
use oxc_span::SourceType as OxcSourceType;

use crate::TypeScript::Read::Collect::Fn as Collect;
use crate::Fault::Enum as Fault;
use crate::Summary as Summary;
use crate::TypeScript::Parse as Parse;
