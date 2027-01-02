//! # Eliminate::Stage::TypeScript::Support::Return::Reduce: apply the first single-return reduction
//!
//! ## Contract
//!
//! - `Fn(Source:&str, FilePath:&str) -> Result::ContractResultType<Option<String>>`:
//!   parse `Source` through the shared OXC boundary, prefer an arrow body
//!   reduction, then a function expression reduction, and return the rewritten
//!   text only when the result still parses; `Ok(None)` when no body qualifies.
//! - Refuses a parse diagnostic as `Error::ContractErrorEnum::Script` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Rewrites one body per pass; the caller re-parses before the next.

/// Reduce the first single-return body in the source, or report none.
///
/// # Errors
///
/// Returns `Error::ContractErrorEnum::Script` when the source does not parse
/// under the file's language.
pub(in crate::Stage::TypeScript) fn Fn(
	Source: &str,

	FilePath: &str,
) -> crate::Contract::Result::ContractResultType<Option<String>> {
	let Language =
		crate::Stage::TypeScript::Support::Entry::LanguageOf::Fn(FilePath)?;

	let Allocator = Allocator::default();

	let Parsed =
		Syntactic::TypeScript::Parse::Fn::Fn(&Allocator, Source, Language);

	match Parsed.diagnostics.is_empty() {
		true => {},

		false => {
			return Err(crate::Contract::Error::ContractErrorEnum::Script {
				Path: FilePath.to_string(),

				Source: Syntactic::TypeScript::Parse::Diagnostics::Fn(&Parsed)
					.join("; "),
			});
		},
	}

	let Program = Parsed.program;

	let Built = SemanticBuilder::new().with_build_nodes(true).build(&Program);

	let Semantic = Built.semantic;

	let Nodes = Semantic.nodes();

	for Node in Nodes.iter() {
		let AstKind::ArrowFunctionExpression(Arrow) = Node.kind() else {
			continue;
		};

		let Some((Start, End, Text)) = super::Arrow::Fn(Source, Arrow) else {
			continue;
		};

		match TryApply(Source, FilePath, vec![(Start, End, Text)]) {
			Some(Next) => return Ok(Some(Next)),

			None => continue,
		}
	}

	for Node in Nodes.iter() {
		let AstKind::Function(Func) = Node.kind() else {
			continue;
		};

		let Some((Start, End, Text)) =
			super::Function::Fn(Source, Nodes, &Semantic, Node.id(), Func)
		else {
			continue;
		};

		match TryApply(Source, FilePath, vec![(Start, End, Text)]) {
			Some(Next) => return Ok(Some(Next)),

			None => continue,
		}
	}

	Ok(None)
}

/// Apply one edit set and accept it only when the text still parses.
fn TryApply(
	Source: &str,

	FilePath: &str,

	Edits: Vec<(usize, usize, String)>,
) -> Option<String> {
	let Next =
		crate::Stage::TypeScript::Support::Edit::Apply::Fn(Source, Edits)
			.ok()?;

	match crate::Stage::TypeScript::Support::Entry::Parses::Fn(&Next, FilePath)
	{
		true => Some(Next),

		false => None,
	}
}

use Syntactic::TypeScript::Oxc::{
	Allocator,
	Ast::{AstKind, ast::*},
	Semantic::{AstNode, SemanticBuilder},
};