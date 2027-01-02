//! # Eliminate::Stage::TypeScript::Support::Export::Default: inline a local initializer exported as default
//!
//! ## Contract
//!
//! - `Fn(Source:&str, FilePath:&str, Options:&Options) -> Result::ContractResultType<Option<String>>`:
//!   parse `Source` through the shared OXC boundary and inline one module-scope
//!   `const`/`let`/`var` binding whose initialiser moves into the adjacent
//!   `export default <Binding>` statement, then remove the declaration; return
//!   the rewritten text only when the result still parses.
//! - `MUST` require a binding identifier declarator with an initialiser, no
//!   mutation, exactly one resolved read whose span is the `export default`
//!   identifier, the declaration as the last declarator of its statement, a
//!   top-level `Program` declaration statement immediately followed by that
//!   export default statement, and only `const`/`let`/`var` declarations
//!   (never `using`/`await using` or `declare`).
//! - `MUST` keep the declaration when a comment sits inside the declaration
//!   outside the initialiser unless `Options.Body.InlineComments` is set; a
//!   leading comment block stays in place (mechanism: `Remove::Fn`).
//! - Refuses a parse diagnostic as `Error::ContractErrorEnum::Script`
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Rewrites one binding per pass; the caller re-parses before the next.
//! - Does not inline `export { X }`, `export { X as default }`, a non-adjacent
//!   declaration, or a declaration that is not the last declarator of its
//!   statement.

/// Inline the first eligible default-exported local initializer, or report none.
///
/// # Errors
///
/// Returns `Error::ContractErrorEnum::Script` when the source does not parse
/// under the file's language.
pub(in crate::Stage::TypeScript) fn Fn(
	Source: &str,

	FilePath: &str,

	Options: &Options::ContractOptionsRow,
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

	let Scoping = Semantic.scoping();

	let Nodes = Semantic.nodes();

	for SymbolId in Scoping.symbol_ids() {
		match Scoping.symbol_is_mutated(SymbolId) {
			true => continue,

			false => {},
		}

		let DeclNode = Nodes.get_node(Scoping.symbol_declaration(SymbolId));

		let AstKind::VariableDeclarator(Decl) = DeclNode.kind() else {
			continue;
		};

		match matches!(&Decl.id, BindingPattern::BindingIdentifier(_)) {
			true => {},

			false => continue,
		}

		let Some(Init) = &Decl.init else {
			continue;
		};

		let DeclParent = Nodes.parent_node(DeclNode.id());

		let AstKind::VariableDeclaration(VarDecl) = DeclParent.kind() else {
			continue;
		};

		match matches!(
			VarDecl.kind,
			VariableDeclarationKind::Const
				| VariableDeclarationKind::Let
				| VariableDeclarationKind::Var
		) {
			true => {},

			false => continue,
		}

		match VarDecl.declare {
			true => continue,

			false => {},
		}

		match Nodes.parent_kind(DeclParent.id()) {
			AstKind::Program(_) => {},

			_ => continue,
		}

		match VarDecl.declarations.last().map(|Each| Each.span)
			== Some(Decl.span)
		{
			true => {},

			false => continue,
		}

		let Some(Index) = Program.body.iter().position(|Item| {
			match Item {
				Statement::VariableDeclaration(Declaration) => {
					Declaration.span == VarDecl.span
				},

				_ => false,
			}
		}) else {
			continue;
		};

		let Some(Statement::ExportDefaultDeclaration(Export)) =
			Program.body.get(Index + 1)
		else {
			continue;
		};

		let ExportDefaultDeclarationKind::Identifier(Target) =
			&Export.declaration
		else {
			continue;
		};

		let References = Scoping.get_resolved_reference_ids(SymbolId);

		match References.len() == 1 {
			true => {},

			false => continue,
		}

		let Reference = Scoping.get_reference(References[0]);

		match Reference.is_read()
			&& !Reference.is_write()
			&& !Reference.is_type()
		{
			true => {},

			false => continue,
		}

		let RefSpan = Semantic.reference_span(Reference);

		match RefSpan == Target.span {
			true => {},

			false => continue,
		}

		let InitSpan = Init.span();

		let (Head, Tail) = match VarDecl.declarations.len() == 1 {
			true => (
				Source.get(VarDecl.span.start as usize..InitSpan.start as usize),

				Source.get(InitSpan.end as usize..VarDecl.span.end as usize),
			),

			false => (
				Source.get(Decl.span.start as usize..InitSpan.start as usize),

				Source.get(InitSpan.end as usize..Decl.span.end as usize),
			),
		};

		let (Some(Head), Some(Tail)) = (Head, Tail) else {
			continue;
		};

		match Head.contains("//")
			|| Head.contains("/*")
			|| Tail.contains("//")
			|| Tail.contains("/*")
		{
			true => match Options.Body.InlineComments {
				true => {},

				false => continue,
			},

			false => {},
		}

		let Some(Replacement) = super::Replace::Fn(Source, Decl, Init) else {
			continue;
		};

		let Some((Start, End)) = super::Remove::Fn(Source, VarDecl, Decl) else {
			continue;
		};

		let Edits = vec![
			(Start, End, String::new()),

			(
				Target.span.start as usize,
				Target.span.end as usize,
				Replacement,
			),
		];

		let Next =
			match crate::Stage::TypeScript::Support::Edit::Apply::Fn(
				Source, Edits,
			) {
				Ok(Next) => Next,

				Err(_) => continue,
			};

		match crate::Stage::TypeScript::Support::Entry::Parses::Fn(
			&Next, FilePath,
		) {
			true => return Ok(Some(Next)),

			false => continue,
		}
	}

	Ok(None)
}

use Syntactic::TypeScript::Oxc::{
	Allocator,
	Ast::{
		AstKind,
		ast::{
			BindingPattern, ExportDefaultDeclarationKind, Statement,
			VariableDeclarationKind,
		},
	},
	GetSpan,
	Semantic::SemanticBuilder,
};

use crate::Contract::Options;