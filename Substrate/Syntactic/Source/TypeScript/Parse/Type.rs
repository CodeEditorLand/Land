//! # Syntactic::TypeScript::Parse::Type: one shared OXC type-text parse

/// Parse one authored type text with OXC in the caller's arena.
///
/// OXC 0.163 exposes no public single-type parser, so this is the one shared
/// type-text boundary: the text is wrapped in `type __Tail = <Text>;`, parsed
/// through the shared `Parse::Fn::Fn` OXC program boundary and the alias's
/// annotation is returned. Invalid type text is refused with one structured
/// diagnostic whose message is `invalid type `<Text>``; a valid parse that
/// yields no alias is refused with `no type parsed for `<Text>``.
pub fn Fn<'a>(
	Allocator: &'a Allocator,

	Text: &str,
) -> Result<TSType<'a>, Vec<Diagnostic>> {
	let Stub = Allocator.alloc_str(&format!("type __Tail = {Text};"));

	let Parsed =
		crate::TypeScript::Parse::Fn::Fn(Allocator, Stub, SourceType::ts());

	if !Parsed.diagnostics.is_empty() {
		return Err(vec![Diagnostic::From_Body(
			format!("TypeScriptParseDiagnostic:invalid-type:{Text}"),
			crate::TypeScript::Parse::Diagnostic::Body {
				Message: format!("invalid type `{Text}`"),

				Severity: String::from("error"),

				Code: None,

				Start: 0,

				End: 0,

				Help: None,
			},
		)]);
	}

	for Each in Parsed.program.body {
		if let Statement::TSTypeAliasDeclaration(Decl) = Each {
			return Ok(Decl.unbox().type_annotation);
		}
	}

	Err(vec![Diagnostic::From_Body(
		format!("TypeScriptParseDiagnostic:no-type:{Text}"),
		crate::TypeScript::Parse::Diagnostic::Body {
			Message: format!("no type parsed for `{Text}`"),

			Severity: String::from("error"),

			Code: None,

			Start: 0,

			End: 0,

			Help: None,
		},
	)])
}

use oxc_allocator::Allocator;
use oxc_ast::ast::{Statement, TSType};
use oxc_span::SourceType;

use crate::TypeScript::Parse::Diagnostic::ParseDiagnostic as Diagnostic;
