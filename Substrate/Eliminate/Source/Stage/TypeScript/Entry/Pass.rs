//! # Eliminate::Stage::TypeScript::Entry::Pass: inline the first eligible binding

/// Inline the first eligible binding in the source, or report none.
pub(in crate::Stage::TypeScript) fn Fn(
	Source:&str,

	FilePath:&str,

	Options:&Options::ContractOptionsRow,
) -> crate::Contract::Result::ContractResultType<Option<String>> {

	let Language = super::LanguageOf::Fn(FilePath)?;

	let Allocator = Allocator::default();

	let Parsed =
		Syntactic::TypeScript::Parse::Fn::Fn(&Allocator, Source, Language);

	match Parsed.diagnostics.is_empty() {
		true => {},

		false => {
			return Err(crate::Contract::Error::ContractErrorEnum::Script {
				Path:FilePath.to_string(),

				Source:Syntactic::TypeScript::Parse::Diagnostics::Fn(&Parsed)
					.join("; "),
			});
		},
	}

	let Program = Parsed.program;

	let Built = SemanticBuilder::new().with_build_nodes(true).build(&Program);

	let Semantic = Built.semantic;

	let Scoping = Semantic.scoping();

	let Nodes = Semantic.nodes();

	let mut Scanner = Scan::AnalysisScan { Effects:vec![], Names:vec![] };

	Syntactic::TypeScript::Traverse::Fn(&Program, &mut Scanner);

	let Hazards = CollectHazards::Fn(&Semantic);

	for SymbolId in Scoping.symbol_ids() {
		match Scoping.symbol_is_mutated(SymbolId) {
			true => continue,

			false => {},
		}

		let DeclNode = Nodes.get_node(Scoping.symbol_declaration(SymbolId));

		if let AstKind::Function(_) = DeclNode.kind() {
			match Inline::Fn(
				Source, FilePath, Options, &Semantic, SymbolId, &Hazards,
			) {
				Some(Next) => return Ok(Some(Next)),

				None => continue,
			}
		}

		let AstKind::VariableDeclarator(Decl) = DeclNode.kind() else {
			continue;
		};

		let BindingPattern::BindingIdentifier(_) = &Decl.id else {
			continue;
		};

		let Some(Init) = &Decl.init else { continue };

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

		let RefNodeID = Reference.node_id();

		// A read inside an export declaration is not an ordinary use: splicing
		// the initialiser into `export { X }` rewrites it into invalid syntax.
		match Exported::Fn(Nodes, RefNodeID) {
			true => continue,

			false => {},
		}

		let DeclParent = Nodes.parent_node(DeclNode.id());

		let AstKind::VariableDeclaration(VarDecl) = DeclParent.kind() else {
			continue;
		};

		let GrandNode = Nodes.parent_node(DeclParent.id());

		match GrandNode.kind() {
			AstKind::ExportNamedDeclaration(_)

			| AstKind::ExportDefaultDeclaration(_) => {
				continue;
			},

			_ => {},
		}

		match Safe::Fn(Init) {
			true => {},

			false => continue,
		}

		// A free name of the initialiser must not be rebound or shadowed
		// between the declaration and the read: the binding holds the value
		// captured at the declaration, not whatever the name reads later.
		let Free = FreeNames::Fn(Init);

		let DeclSpan = Decl.span;

		match Hazards.Writes.iter().chain(Hazards.Bindings.iter()).any(
			|(Name, Span)| {
				Free.iter().any(|Each| Each == Name)

					&& Span.start >= DeclSpan.end
					&& Span.end <= RefSpan.start
			},
		) {
			true => continue,

			false => {},
		}

		let mut Counter = Counter::AnalysisCounter { Nodes:0 };

		Counter.visit_expression(Init);

		match Counter.Nodes <= Options.Body.MaxSize {
			true => {},

			false => continue,
		}

		// A comment block on the lines directly above the declaration belongs
		// to it: without `InlineComments` the binding is kept, with it the
		// block is carried to the read's line below.
		let Leading = Leading::Fn(Source, VarDecl.span.start as usize);

		match Leading {
			Some(_) => {
		match Options.Body.InlineComments {
					true => {},

					false => continue,
				}
			},

			None => {},
		}

		let InitSpan = Init.span();

		// A comment inside the declaration outside the carried initialiser
		// would be deleted with the line: keep the binding unless the caller
		// opted into dropping comments.
		match !Options.Body.InlineComments {
			true => {
				let Head = Source
					.get(VarDecl.span.start as usize..InitSpan.start as usize)
					.unwrap_or("");

				let Tail = Source
					.get(InitSpan.end as usize..VarDecl.span.end as usize)
					.unwrap_or("");

				match Head.contains("//")

					|| Head.contains("/*")

					|| Tail.contains("//")

					|| Tail.contains("/*")

				{
					true => continue,

					false => {},
				}
			},

			false => {},
		}

		// A single-use initialiser may move past other statements; one read
		// inside a loop or closure must be stable: a literal, or a pure read
		// whose names cannot change after the declaration.
		let Stable = Stable::Fn(Init, &Free, &Hazards, DeclSpan.end);

		match Stable || !Escapes::Fn(Nodes, RefNodeID, GrandNode.id()) {
			true => {},

			false => continue,
		}

		// An impure or non-movable initialiser that is not stable may only
		// enter the next statement, must be evaluated before earlier effects
		// in it, and must not share a free name with an expression evaluated
		// before the read.
		let Impure = !Pure::Fn(Init);

		match (Impure || !Movable::Fn(Init)) && !Stable {
			true => {
				let ContainerID = Nodes.parent_id(DeclParent.id());

				let Some(Spans) = Statements::Fn(&Nodes.kind(ContainerID))

				else {
					continue;
				};

				let DeclSpan = Nodes.get_node(DeclParent.id()).span();

				let Some(DeclIndex) =
					Spans.iter().position(|Each| *Each == DeclSpan)

				else {
					continue;
				};

				let Some(UseSpan) =
					EnclosingStatement::Fn(Nodes, RefNodeID, ContainerID)

				else {
					continue;
				};

				let Some(UseIndex) =
					Spans.iter().position(|Each| *Each == UseSpan)

				else {
					continue;
				};

				match UseIndex == DeclIndex + 1 {
					true => {},

					false => continue,
				}

				let Before = |Each:&Span| {
					Each.start >= UseSpan.start && Each.end <= RefSpan.start
				};

				match Scanner.Effects.iter().any(Before) {
					true => continue,

					false => {},
				}

				match Scanner.Names.iter().any(|(Name, Span)| {
					Before(Span) && Free.iter().any(|Each| Each == Name)
				}) {
					true => continue,

					false => {},
				}
			},

			false => {},
		}

		let InitText =
			match Source.get(InitSpan.start as usize..InitSpan.end as usize) {
				Some(Text) => Text,

				None => continue,
			};

		let Replacement = match &Decl.type_annotation {
			Some(Annotation) => {
				let TypeSpan = Annotation.type_annotation.span();

				let TypeText = match Source
					.get(TypeSpan.start as usize..TypeSpan.end as usize)

				{
					Some(Text) => Text,

					None => continue,
				};

				format!("({InitText} satisfies {TypeText})")
			},

			None => {
				match NeedsParens::Fn(Nodes, RefNodeID, RefSpan, Init) {
					true => format!("({InitText})"),

					false => InitText.to_string(),
				}
			},
		};

		let mut Edits:Vec<(usize, usize, String)> =
			vec![(RefSpan.start as usize, RefSpan.end as usize, Replacement)];

		match VarDecl.declarations.len() == 1 {
			true => {
				let (Start, End) = LineRange::Fn(Source, VarDecl.span);

				Edits.push((Start, End, String::new()));
			},

			false => {
				match DeclaratorRange::Fn(Source, Decl.span) {
					Some((Start, End)) => {
						Edits.push((Start, End, String::new()))
					},

					None => continue,
				}
			},
		}

		if let Some((BlockStart, BlockEnd)) = Leading {
		match Options.Body.InlineComments {
				true => {
					let CommentText = Source
						.get(BlockStart..BlockEnd)
						.unwrap_or("")
						.to_string();

					let UseLine = Source
						.get(..RefSpan.start as usize)
						.and_then(|Head| Head.rfind('\n'))
						.map(|Index| Index + 1)
						.unwrap_or(0);

					Edits.push((BlockStart, BlockEnd, String::new()));

					Edits.push((UseLine, UseLine, CommentText));
				},

				false => {},
			}
		}

		let Next = Apply::Fn(Source, Edits).map_err(|Cause| {
			crate::Contract::Error::ContractErrorEnum::Script {
				Path:FilePath.to_string(),

				Source:Cause,
			}
		})?;

		// A rewrite that no longer parses is refused here rather than turned
		// into a parse failure of the whole file on the next pass.
		match super::Parses::Fn(&Next, FilePath) {
			true => return Ok(Some(Next)),

			false => continue,
		}
	}

	Ok(None)
}

use Syntactic::TypeScript::{
	Oxc::{
		Allocator,
		Ast::{AstKind, ast::*},
		GetSpan,
		Semantic::{AstNode, AstNodes, NodeId, SemanticBuilder, SymbolId},
		SourceType,
		Span,
	},
	Traverse::Visit,
};

use crate::{
	Contract::Options,
	Stage::TypeScript::Support::{
		Analysis::{
			CollectHazards,
			Counter,
			EnclosingStatement,
			FreeNames,
			Scan,
			Statements,
		},
		Binding::{
			Escapes,
			Exported,
			Movable,
			NeedsParens,
			Pure,
			Safe,
			Stable,
		},
		Edit::{Apply, DeclaratorRange, Leading, LineRange},
		Function::Inline,
	},
};
