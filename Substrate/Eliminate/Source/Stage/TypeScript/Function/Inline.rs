//! # Eliminate::Stage::TypeScript::Function::Inline: inline one single-use function declaration

/// The inlined text for a single-use function declaration called once, or
/// `None` when the declaration is not eligible.
///
/// The call site keeps its arguments and receives an arrow built from the
/// declaration's own parameter list, return type and body; the declaration
/// statement is removed.
pub(in crate::Stage::TypeScript) fn Fn(
	Source:&str,

	FilePath:&str,

	Options:&Options::Struct,

	Semantic:&oxc_semantic::Semantic<'_>,

	SymbolId:SymbolId,

	Hazards:&crate::Stage::TypeScript::Support::Analysis::Hazards::Struct,
) -> Option<String> {
	let Scoping = Semantic.scoping();

	let Nodes = Semantic.nodes();

	let DeclNode = Nodes.get_node(Scoping.symbol_declaration(SymbolId));

	let AstKind::Function(Func) = DeclNode.kind() else {
		return None;
	};

	match Func.r#type {
		FunctionType::FunctionDeclaration => {},

		_ => return None,
	}

	let Some(Body) = &Func.body else { return None };

	// A generic, generator, `this`-parameterised or overloaded declaration
	// has no single arrow form that keeps its signature.
	match Func.type_parameters.is_some()
		|| Func.generator
		|| Func.this_param.is_some()
		|| Scoping.symbol_declarations(SymbolId).count() != 1
	{
		true => return None,

		false => {},
	}

	// An exported declaration keeps its name.
	match super::ExportedDeclaration::Fn(Source, Func.span) {
		true => return None,

		false => {},
	}

	let References = Scoping.get_resolved_reference_ids(SymbolId);

	match References.len() == 1 {
		true => {},

		false => return None,
	}

	let Reference = Scoping.get_reference(References[0]);

	match Reference.is_read() && !Reference.is_write() && !Reference.is_type() {
		true => {},

		false => return None,
	}

	let RefSpan = Semantic.reference_span(Reference);

	let RefNodeID = Reference.node_id();

	// A read in an export name is not an ordinary use: `export { F }` would
	// become `export { (() => ...) }`.
	match Exported::Fn(Nodes, RefNodeID) {
		true => return None,

		false => {},
	}

	// The read must sit where a function value is an ordinary expression: a
	// plain call callee or an argument, never a member base, a `new` target,
	// a superclass or an optional/typed call, which depend on the
	// declaration's own function object (`name`, `length`, constructibility).
	let Position = match Nodes.parent_kind(RefNodeID) {
		AstKind::CallExpression(Call) => {
			match Call.callee.span() == RefSpan {
				true => !Call.optional && Call.type_arguments.is_none(),

				false => true,
			}
		},

		AstKind::StaticMemberExpression(_)
		| AstKind::ComputedMemberExpression(_)
		| AstKind::PrivateFieldExpression(_)
		| AstKind::NewExpression(_)
		| AstKind::Class(_) => false,

		_ => true,
	};

	match Position {
		true => {},

		false => return None,
	}

	// A call inside the declaration's own body is recursion: the body would
	// be spliced into itself while the declaration is removed.
	match Nodes.ancestors(RefNodeID).any(|Each| Each.id() == DeclNode.id()) {
		true => return None,

		false => {},
	}

	// An arrow has no own `this`, `super` or `arguments`; a body that reads
	// one would change meaning when moved into the arrow.
	match super::Forbidden::Fn(Body) {
		true => return None,

		false => {},
	}

	// The body's free names must resolve to the same bindings at the call
	// site: a nested scope there that declares one of them would shadow it.
	let Free = super::FreeBody::Fn(Body);

	match Nodes.ancestors(RefNodeID).any(|Each| {
		let Span = Each.span();

		match Span.start <= Func.span.start && Span.end >= Func.span.end {
			true => false,

			false => {
				Hazards.Bindings.iter().any(|(Name, Bound)| {
					Free.iter().any(|Each| Each == Name)
						&& Bound.start >= Span.start
						&& Bound.end <= Span.end
				})
			},
		}
	}) {
		true => return None,

		false => {},
	}

	let Leading = Leading::Fn(Source, Func.span.start as usize);

	match Leading {
		Some(_) => {
			match Options.InlineComments {
				true => {},

				false => return None,
			}
		},

		None => {},
	}

	// A comment inside the declaration outside the carried parameters, return
	// type and body would be deleted with the line.
	match !Options.InlineComments {
		true => {
			let Start = Func.span.start as usize;

			let ParamsStart = Func.params.span.start as usize;

			let ParamsEnd = Func.params.span.end as usize;

			let (ReturnStart, ReturnEnd) = match &Func.return_type {
				Some(Annotation) => {
					(
						Annotation.span.start as usize,
						Annotation.span.end as usize,
					)
				},

				None => (ParamsEnd, ParamsEnd),
			};

			let Head = Source.get(Start..ParamsStart).unwrap_or("");

			let Mid = Source.get(ParamsEnd..ReturnStart).unwrap_or("");

			let Gap =
				Source.get(ReturnEnd..Body.span.start as usize).unwrap_or("");

			let Tail = Source
				.get(Body.span.end as usize..Func.span.end as usize)
				.unwrap_or("");

			match [Head, Mid, Gap, Tail]
				.iter()
				.any(|Text| Text.contains("//") || Text.contains("/*"))
			{
				true => return None,

				false => {},
			}
		},

		false => {},
	}

	let mut Counter = Counter::Struct { Nodes:0 };

	Counter.visit_function_body(Body);

	match Counter.Nodes <= Options.MaxSize {
		true => {},

		false => return None,
	}

	let ParamsText = Source
		.get(Func.params.span.start as usize..Func.params.span.end as usize)?;

	let ParamsText = match ParamsText.starts_with('(') {
		true => ParamsText.to_string(),

		false => format!("({ParamsText})"),
	};

	let ReturnText = match &Func.return_type {
		Some(Annotation) => {
			Source.get(
				Annotation.span.start as usize..Annotation.span.end as usize,
			)?
		},

		None => "",
	};

	let BodyText =
		Source.get(Body.span.start as usize..Body.span.end as usize)?;

	let Async = match Func.r#async {
		true => "async ",

		false => "",
	};

	let Replacement =
		format!("({Async}{ParamsText}{ReturnText} => {BodyText})");

	let (Start, End) = LineRange::Fn(Source, Func.span);

	let mut Edits:Vec<(usize, usize, String)> = vec![
		(RefSpan.start as usize, RefSpan.end as usize, Replacement),
		(Start, End, String::new()),
	];

	if let Some((BlockStart, BlockEnd)) = Leading {
		match Options.InlineComments {
			true => {
				let CommentText =
					Source.get(BlockStart..BlockEnd).unwrap_or("").to_string();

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

	let Next = Apply::Fn(Source, Edits).ok()?;

	match Parses::Fn(&Next, FilePath) {
		true => Some(Next),

		false => None,
	}
}

use oxc_ast::{AstKind, ast::*};
use oxc_ast_visit::Visit;
use oxc_semantic::SymbolId;
use oxc_span::GetSpan;

use crate::Contract::Options;
use crate::Stage::TypeScript::Support::Analysis::Counter;
use crate::Stage::TypeScript::Support::Binding::Exported;
use crate::Stage::TypeScript::Support::Edit::{Apply, Leading, LineRange};
use crate::Stage::TypeScript::Support::Entry::Parses;
