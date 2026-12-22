//! # Eliminate::TypeScript: inline single-use TS/JS bindings
//!
//! ## Contract
//!
//! - `Fn(Source:&str, FilePath:&str, Options:&Options::Struct) ->
//!   Result::Type<(Option<String>, usize)>` and `Checked(..., Validator)`:
//!   parse one script file with OXC, resolve every symbol through the semantic
//!   model, and inline the first eligible `const`/`let` declaration per pass
//!   until none is left; return the new text and how many bindings moved, or
//!   `(None, 0)`. `Checked` runs the supplied error-code counter on the
//!   original and each candidate.
//! - `MUST` inline only a binding that is not mutated, declared with a
//!   `BindingIdentifier`, has an initialiser, has exactly one resolved
//!   reference that is a read and not a write or type reference, is not
//!   exported, passes `Safe`, fits `Options.MaxSize` and, unless
//!   `Options.InlineComments` is set, has no leading comment (mechanism:
//!   `continue` guards).
//! - `MUST` inline a single-use function declaration at its one read only when
//!   the read is an ordinary expression position (a plain call callee or an
//!   argument; never a member base, `new` target, superclass, export name,
//!   optional or type-argument call), the read is not inside the declaration's
//!   own body, the declaration is not exported, generic, a generator,
//!   overloaded or `this`-parameterised, the body reads no `this`, `super` or
//!   `arguments`, no name the body reads freely is shadowed in a scope
//!   enclosing the read (`FreeBody`), and the rewritten text still parses
//!   (mechanism: `Function`, `Forbidden`, `Parses`).
//! - `MUST` refuse a rewrite whose text no longer parses (mechanism: `Parses`
//!   in `Pass` and `Function`).
//! - `MUST` keep a non-stable initialiser out of a loop, closure or function
//!   body below the declaration (mechanism: `Stable`, `Escapes`).
//! - `MUST` refuse a binding whose initialiser's free names are rebound or
//!   shadowed between the declaration and the read (mechanism: `Hazards`,
//!   `CollectHazards`).
//! - `MUST` carry a binding's type annotation into the replacement as `(<init>
//!   satisfies <Type>)` so the assignment check and the type survive the inline
//!   (mechanism: `Decl.type_annotation`, `Replacement`).
//! - `MUST` inline an impure or non-movable initialiser only into the statement
//!   immediately after its declaration, only when the read is evaluated before
//!   any effectful expression of that statement, and only when none of the
//!   initialiser's free names appears in an expression evaluated before the
//!   read (mechanism: `Movable`, `Scan`, `Statements`, `EnclosingStatement`).
//! - `MUST` accept a candidate only when the type checker, where it runs on
//!   both texts, reports no error code with a higher count than the original
//!   had (mechanism: `Validate`, `match`).
//! - Refuses an unsupported extension and a parse diagnostic as
//!   `Error::Enum::Script` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Inlines one binding per pass; the text is re-parsed before the next
//!   binding is located.
//! - Does not type-check in `Fn` or when the validator returns `None`; the
//!   candidate is then accepted without that guard.
//! - Does not guarantee the output compiles beyond the error-code count
//!   comparison.

use std::path::Path;

use oxc_allocator::Allocator;
use oxc_ast::{AstKind, ast::*};
use oxc_ast_visit::Visit;
use oxc_parser::Parser;
use oxc_semantic::{AstNode, AstNodes, NodeId, SemanticBuilder, SymbolId};
use oxc_span::{GetSpan, SourceType, Span};

use crate::Options;

/// Error codes and their counts for one candidate text, or `None` when the
/// checker cannot run.
pub type Validator = fn(
	&str,

	&std::path::Path,
) -> Option<bbtree::unsync::BBTreeMap<String, usize>>;

/// Inline single-use bindings in one script source without a type-check
/// guard; returns the new text and how many bindings moved.
///
/// # Errors
///
/// Returns `Error::Enum::Script` for an unsupported extension, a parse
/// diagnostic or an overlapping edit.
pub fn Fn(
	Source:&str,

	FilePath:&str,

	Options:&Options::Struct,
) -> crate::Result::Type<(Option<String>, usize)> {
	Run(Source, FilePath, Options, None)
}

/// Inline single-use bindings in one script source, accepting a candidate only
/// when `Validate` reports no error code with a higher count than the original
/// had.
///
/// # Errors
///
/// Returns `Error::Enum::Script` for an unsupported extension, a parse
/// diagnostic or an overlapping edit.
pub fn Checked(
	Source:&str,

	FilePath:&str,

	Options:&Options::Struct,

	Validate:Validator,
) -> crate::Result::Type<(Option<String>, usize)> {
	Run(Source, FilePath, Options, Some(Validate))
}

/// The pass loop shared by `Fn` and `Checked`.
///
/// One binding per pass: the text is re-parsed before the next binding is
/// located, so an inlined initialiser that names another candidate is never
/// copied stale. The loop runs until no binding is eligible.
fn Run(
	Source:&str,

	FilePath:&str,

	Options:&Options::Struct,

	Validate:Option<Validator>,
) -> crate::Result::Type<(Option<String>, usize)> {
	match Validate {
		None => Loop(Source, FilePath, Options, None),

		Some(Check) => {
			// Type-checking a script is the expensive part of the guard, so the
			// whole inlining runs first and only the final text is compared
			// with the original. When that comparison holds, every candidate
			// the unguarded loop accepted is kept for one pair of checks; when
			// it does not, the per-candidate loop refuses at the last good
			// text, exactly as it always has.
			let (Final, Count) = Loop(Source, FilePath, Options, None)?;

			let Text = match Final {
				Some(Text) => Text,

				None => return Ok((None, 0)),
			};

			let Path = std::path::Path::new(FilePath);

			match (Check(Source, Path), Check(&Text, Path)) {
				(Some(Limit), Some(Candidate)) => {
					let Valid = Candidate.iter().all(|(Code, Count)| {
						*Count <= Limit.get(Code).copied().unwrap_or(0)
					});

					match Valid {
						true => Ok((Some(Text), Count)),

						false => Loop(Source, FilePath, Options, Some(Check)),
					}
				},

				_ => Ok((Some(Text), Count)),
			}
		},
	}
}

/// The inlining loop: one binding per pass until none is eligible. When
/// `Validate` is set, each candidate is checked against the original text and
/// a rewrite that adds an error code the original did not have stops the loop
/// at the last good text.
fn Loop(
	Source:&str,

	FilePath:&str,

	Options:&Options::Struct,

	Validate:Option<Validator>,
) -> crate::Result::Type<(Option<String>, usize)> {
	let mut Working = Source.to_string();

	let mut Inlined = 0usize;

	let Path = std::path::Path::new(FilePath);

	let mut Baseline:Option<Option<bbtree::unsync::BBTreeMap<String, usize>>> =
		None;

	loop {
		match Pass(&Working, FilePath, Options)? {
			Some(Next) => {
				// The baseline is taken only when a candidate exists: a file
				// with no eligible binding never pays for a type-check.
				let Limit = Baseline.get_or_insert_with(|| {
					Validate.and_then(|Check| Check(&Working, Path))
				});

				let Valid = match &*Limit {
					Some(Limit) => {
						match Validate.and_then(|Check| Check(&Next, Path)) {
							Some(Candidate) => {
								Candidate.iter().all(|(Code, Count)| {
									*Count
										<= Limit.get(Code).copied().unwrap_or(0)
								})
							},

							None => true,
						}
					},

					None => true,
				};

				match Valid {
					true => {
						Working = Next;

						Inlined += 1;
					},

					false => break,
				}
			},

			None => break,
		}
	}

	match Inlined {
		0 => Ok((None, 0)),

		_ => Ok((Some(Working), Inlined)),
	}
}

/// Inline the first eligible binding in the source, or report none.
fn Pass(
	Source:&str,

	FilePath:&str,

	Options:&Options::Struct,
) -> crate::Result::Type<Option<String>> {
	let Language = LanguageOf(FilePath)?;

	let Allocator = Allocator::default();

	let Parsed = Parser::new(&Allocator, Source, Language).parse();

	match Parsed.diagnostics.is_empty() {
		true => {},

		false => {
			return Err(crate::Error::Enum::Script {
				Path:FilePath.to_string(),

				Source:Parsed
					.diagnostics
					.iter()
					.map(|Each| Each.to_string())
					.collect::<Vec<_>>()
					.join("; "),
			});
		},
	}

	let Program = Parsed.program;

	let Built = SemanticBuilder::new().with_build_nodes(true).build(&Program);

	let Semantic = Built.semantic;

	let Scoping = Semantic.scoping();

	let Nodes = Semantic.nodes();

	let mut Scanner = Scan { Effects:vec![], Names:vec![] };

	Scanner.visit_program(&Program);

	let Hazards = CollectHazards(&Semantic);

	for SymbolId in Scoping.symbol_ids() {
		match Scoping.symbol_is_mutated(SymbolId) {
			true => continue,

			false => {},
		}

		let DeclNode = Nodes.get_node(Scoping.symbol_declaration(SymbolId));

		if let AstKind::Function(_) = DeclNode.kind() {
			match Function(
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
		match Exported(Nodes, RefNodeID) {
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

		match Safe(Init) {
			true => {},

			false => continue,
		}

		// A free name of the initialiser must not be rebound or shadowed
		// between the declaration and the read: the binding holds the value
		// captured at the declaration, not whatever the name reads later.
		let Free = FreeNames(Init);

		let DeclSpan = Decl.span;

		let Shadowed =
			Hazards.Writes.iter().chain(Hazards.Bindings.iter()).any(
				|(Name, Span)| {
					Free.iter().any(|Each| Each == Name)
						&& Span.start >= DeclSpan.end
						&& Span.end <= RefSpan.start
				},
			);

		match Shadowed {
			true => continue,

			false => {},
		}

		let mut Counter = Counter { Nodes:0 };

		Counter.visit_expression(Init);

		match Counter.Nodes <= Options.MaxSize {
			true => {},

			false => continue,
		}

		// A comment block on the lines directly above the declaration belongs
		// to it: without `InlineComments` the binding is kept, with it the
		// block is carried to the read's line below.
		let Leading = Leading(Source, VarDecl.span.start as usize);

		match Leading {
			Some(_) => {
				match Options.InlineComments {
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
		match !Options.InlineComments {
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
		let Stable = Stable(Init, &Free, &Hazards, DeclSpan.end);

		match Stable || !Escapes(Nodes, RefNodeID, GrandNode.id()) {
			true => {},

			false => continue,
		}

		// An impure or non-movable initialiser that is not stable may only
		// enter the next statement, must be evaluated before earlier effects
		// in it, and must not share a free name with an expression evaluated
		// before the read.
		let Impure = !Pure(Init);

		match (Impure || !Movable(Init)) && !Stable {
			true => {
				let ContainerID = Nodes.parent_id(DeclParent.id());

				let Some(Spans) = Statements(&Nodes.kind(ContainerID)) else {
					continue;
				};

				let DeclSpan = Nodes.get_node(DeclParent.id()).span();

				let Some(DeclIndex) =
					Spans.iter().position(|Each| *Each == DeclSpan)
				else {
					continue;
				};

				let Some(UseSpan) =
					EnclosingStatement(Nodes, RefNodeID, ContainerID)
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

				let Shared = Scanner.Names.iter().any(|(Name, Span)| {
					Before(Span) && Free.iter().any(|Each| Each == Name)
				});

				match Shared {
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
				match NeedsParens(Nodes, RefNodeID, RefSpan, Init) {
					true => format!("({InitText})"),

					false => InitText.to_string(),
				}
			},
		};

		let mut Edits:Vec<(usize, usize, String)> =
			vec![(RefSpan.start as usize, RefSpan.end as usize, Replacement)];

		match VarDecl.declarations.len() == 1 {
			true => {
				let (Start, End) = LineRange(Source, VarDecl.span);

				Edits.push((Start, End, String::new()));
			},

			false => {
				match DeclaratorRange(Source, Decl.span) {
					Some((Start, End)) => {
						Edits.push((Start, End, String::new()))
					},

					None => continue,
				}
			},
		}

		if let Some((BlockStart, BlockEnd)) = Leading {
			match Options.InlineComments {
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

		let Next = Apply(Source, Edits).map_err(|Cause| {
			crate::Error::Enum::Script {
				Path:FilePath.to_string(),

				Source:Cause,
			}
		})?;

		// A rewrite that no longer parses is refused here rather than turned
		// into a parse failure of the whole file on the next pass.
		match Parses(&Next, FilePath) {
			true => return Ok(Some(Next)),

			false => continue,
		}
	}

	Ok(None)
}

/// The inlined text for a single-use function declaration called once, or
/// `None` when the declaration is not eligible.
///
/// The call site keeps its arguments and receives an arrow built from the
/// declaration's own parameter list, return type and body; the declaration
/// statement is removed.
fn Function(
	Source:&str,

	FilePath:&str,

	Options:&Options::Struct,

	Semantic:&oxc_semantic::Semantic<'_>,

	SymbolId:SymbolId,

	Hazards:&Hazards,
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
	match ExportedDeclaration(Source, Func.span) {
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
	match Exported(Nodes, RefNodeID) {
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
	match Forbidden(Body) {
		true => return None,

		false => {},
	}

	// The body's free names must resolve to the same bindings at the call
	// site: a nested scope there that declares one of them would shadow it.
	let Free = FreeBody(Body);

	let Shadowed = Nodes.ancestors(RefNodeID).any(|Each| {
		let Span = Each.span();

		let Contains =
			Span.start <= Func.span.start && Span.end >= Func.span.end;

		match Contains {
			true => false,

			false => {
				Hazards.Bindings.iter().any(|(Name, Bound)| {
					Free.iter().any(|Each| Each == Name)
						&& Bound.start >= Span.start
						&& Bound.end <= Span.end
				})
			},
		}
	});

	match Shadowed {
		true => return None,

		false => {},
	}

	let Leading = Leading(Source, Func.span.start as usize);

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

			let BodyStart = Body.span.start as usize;

			let BodyEnd = Body.span.end as usize;

			let Head = Source.get(Start..ParamsStart).unwrap_or("");

			let Mid = Source.get(ParamsEnd..ReturnStart).unwrap_or("");

			let Gap = Source.get(ReturnEnd..BodyStart).unwrap_or("");

			let Tail =
				Source.get(BodyEnd..Func.span.end as usize).unwrap_or("");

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

	let mut Counter = Counter { Nodes:0 };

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

	let (Start, End) = LineRange(Source, Func.span);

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

	let Next = Apply(Source, Edits).ok()?;

	match Parses(&Next, FilePath) {
		true => Some(Next),

		false => None,
	}
}

/// The names a function body reads but does not declare: the names whose
/// resolution must stay the same when the body moves to the call site.
fn FreeBody(Body:&FunctionBody) -> Vec<String> {
	struct Collector {
		/// Names referenced in the body, in visit order.
		Names:Vec<String>,

		/// Names the body itself declares.
		Locals:Vec<String>,
	}

	impl<'a> Visit<'a> for Collector {
		fn visit_identifier_reference(
			&mut self,

			Each:&IdentifierReference<'a>,
		) {
			let Name = Each.name.to_string();

			match self.Names.contains(&Name) {
				true => {},

				false => self.Names.push(Name),
			}
		}

		fn visit_binding_identifier(&mut self, Each:&BindingIdentifier<'a>) {
			let Name = Each.name.to_string();

			match self.Locals.contains(&Name) {
				true => {},

				false => self.Locals.push(Name),
			}
		}
	}

	let mut Collector = Collector { Names:vec![], Locals:vec![] };

	Collector.visit_function_body(Body);

	Collector
		.Names
		.into_iter()
		.filter(|Name| !Collector.Locals.contains(Name))
		.collect()
}

/// Whether the declaration at `Span` is preceded by `export` or
/// `export default`: oxc's parent chain for an exported function declaration
/// does not reach the export declaration, so the text before the span decides.
fn ExportedDeclaration(Source:&str, Span:Span) -> bool {
	let Head = Source.get(..Span.start as usize).unwrap_or("");

	let Trimmed = Head.trim_end();

	Trimmed.ends_with("export") || Trimmed.ends_with("export default")
}

/// Whether the body reads `this`, `super` or `arguments`, which an arrow
/// function does not bind of its own.
fn Forbidden(Body:&FunctionBody) -> bool {
	struct Finder {
		/// True once a forbidden read is seen.
		Found:bool,
	}

	impl<'a> Visit<'a> for Finder {
		fn visit_this_expression(&mut self, _Each:&ThisExpression) {
			self.Found = true;
		}

		fn visit_super(&mut self, _Each:&Super) { self.Found = true; }

		fn visit_identifier_reference(
			&mut self,

			Each:&IdentifierReference<'a>,
		) {
			match Each.name == "arguments" {
				true => self.Found = true,

				false => {},
			}
		}
	}

	let mut Finder = Finder { Found:false };

	Finder.visit_function_body(Body);

	Finder.Found
}

/// Whether the text parses under the file's language.
fn Parses(Source:&str, FilePath:&str) -> bool {
	match LanguageOf(FilePath) {
		Ok(Language) => {
			let Allocator = Allocator::default();

			Parser::new(&Allocator, Source, Language)
				.parse()
				.diagnostics
				.is_empty()
		},

		Err(_) => false,
	}
}

/// The source type a path's extension names, or a refusal.
fn LanguageOf(FilePath:&str) -> crate::Result::Type<SourceType> {
	match crate::Language::Of(Path::new(FilePath)) {
		Some(crate::Language::Enum::TS) => Ok(SourceType::ts()),

		Some(crate::Language::Enum::TSX) => Ok(SourceType::tsx()),

		Some(crate::Language::Enum::JS) => Ok(SourceType::unambiguous()),

		Some(crate::Language::Enum::JSX) => Ok(SourceType::jsx()),

		_ => {
			Err(crate::Error::Enum::Script {
				Path:FilePath.to_string(),

				Source:"unsupported extension".to_string(),
			})
		},
	}
}

/// Whether the initialiser may move past an intervening statement: a literal,
/// a bare name or a parenthesised one; a member read copies the property and
/// leaves the base mutable, so it stays adjacent.
fn Movable(E:&Expression) -> bool {
	match E {
		Expression::StringLiteral(_)
		| Expression::NumericLiteral(_)
		| Expression::BooleanLiteral(_)
		| Expression::NullLiteral(_)
		| Expression::BigIntLiteral(_)
		| Expression::RegExpLiteral(_)
		| Expression::Identifier(_) => true,

		Expression::TemplateLiteral(Template) => {
			Template.expressions.is_empty()
		},

		Expression::ParenthesizedExpression(Inner) => {
			Movable(&Inner.expression)
		},

		_ => false,
	}
}

/// The effectful spans and identifier references of the whole program, scanned
/// once per pass.
struct Scan {
	/// Spans of effectful expressions.
	Effects:Vec<Span>,

	/// Every identifier reference with its span.
	Names:Vec<(String, Span)>,
}

impl<'a> Visit<'a> for Scan {
	fn enter_node(&mut self, Kind:AstKind<'a>) {
		match Kind {
			AstKind::CallExpression(_)
			| AstKind::NewExpression(_)
			| AstKind::TaggedTemplateExpression(_)
			| AstKind::AssignmentExpression(_)
			| AstKind::UpdateExpression(_)
			| AstKind::AwaitExpression(_)
			| AstKind::YieldExpression(_)
			| AstKind::ImportExpression(_) => self.Effects.push(Kind.span()),

			AstKind::UnaryExpression(Unary)
				if matches!(Unary.operator, UnaryOperator::Delete) =>
			{
				self.Effects.push(Kind.span());
			},

			AstKind::IdentifierReference(ID) => {
				self.Names.push((ID.name.to_string(), ID.span));
			},

			_ => {},
		}
	}
}

/// The spans of the statement list a container holds, or `None` for a
/// container kind this walker does not index.
fn Statements(Kind:&AstKind<'_>) -> Option<Vec<Span>> {
	match Kind {
		AstKind::BlockStatement(Block) => {
			Some(Block.body.iter().map(|Each| Each.span()).collect())
		},

		AstKind::FunctionBody(Body) => {
			Some(Body.statements.iter().map(|Each| Each.span()).collect())
		},

		AstKind::Program(Prog) => {
			Some(Prog.body.iter().map(|Each| Each.span()).collect())
		},

		AstKind::SwitchCase(Case) => {
			Some(Case.consequent.iter().map(|Each| Each.span()).collect())
		},

		_ => None,
	}
}

/// The span of the statement that contains `ID` inside `Container`.
fn EnclosingStatement(
	Nodes:&AstNodes,

	ID:NodeId,

	Container:NodeId,
) -> Option<Span> {
	for Anc in Nodes.ancestors(ID) {
		match Nodes.parent_id(Anc.id()) == Container {
			true => return Some(Anc.span()),

			false => {},
		}
	}

	None
}

/// The identifier names an expression reads.
fn FreeNames(E:&Expression) -> Vec<String> {
	struct Collector {
		/// Names seen so far, in visit order.
		Names:Vec<String>,
	}

	impl<'a> Visit<'a> for Collector {
		fn visit_identifier_reference(&mut self, It:&IdentifierReference<'a>) {
			let Name = It.name.to_string();

			match self.Names.contains(&Name) {
				true => {},

				false => self.Names.push(Name),
			}
		}
	}

	let mut Collector = Collector { Names:vec![] };

	Collector.visit_expression(E);

	Collector.Names
}

/// Whether the initialiser is one of the shapes the port inlines.
fn Safe(E:&Expression) -> bool {
	matches!(
		E,
		Expression::StringLiteral(_)
			| Expression::NumericLiteral(_)
			| Expression::BooleanLiteral(_)
			| Expression::NullLiteral(_)
			| Expression::BigIntLiteral(_)
			| Expression::RegExpLiteral(_)
			| Expression::TemplateLiteral(_)
			| Expression::ArrayExpression(_)
			| Expression::ObjectExpression(_)
			| Expression::FunctionExpression(_)
			| Expression::ArrowFunctionExpression(_)
			| Expression::CallExpression(_)
			| Expression::NewExpression(_)
			| Expression::Identifier(_)
			| Expression::StaticMemberExpression(_)
			| Expression::ComputedMemberExpression(_)
			| Expression::BinaryExpression(_)
			| Expression::LogicalExpression(_)
			| Expression::ConditionalExpression(_)
			| Expression::AwaitExpression(_)
			| Expression::ParenthesizedExpression(_)
			| Expression::UnaryExpression(_)
			| Expression::ChainExpression(_)
			| Expression::TSAsExpression(_)
			| Expression::TSNonNullExpression(_)
			| Expression::TSSatisfiesExpression(_)
			| Expression::TaggedTemplateExpression(_)
			| Expression::ClassExpression(_)
			| Expression::JSXElement(_)
			| Expression::JSXFragment(_)
			| Expression::SequenceExpression(_)
			| Expression::AssignmentExpression(_)
			| Expression::YieldExpression(_)
	)
}

/// Whether the initialiser is a literal, a name or a member read of one: it
/// can move past other statements without reordering an effect.
fn Pure(E:&Expression) -> bool {
	match E {
		Expression::StringLiteral(_)
		| Expression::NumericLiteral(_)
		| Expression::BooleanLiteral(_)
		| Expression::NullLiteral(_)
		| Expression::BigIntLiteral(_)
		| Expression::RegExpLiteral(_)
		| Expression::Identifier(_) => true,

		Expression::TemplateLiteral(Template) => {
			Template.expressions.is_empty()
		},

		Expression::StaticMemberExpression(Member) => Pure(&Member.object),

		Expression::ParenthesizedExpression(Inner) => Pure(&Inner.expression),

		_ => false,
	}
}

/// Whether the initialiser yields the same value when evaluated again inside
/// a loop or closure: a literal, or a bare name whose only binding is its own
/// declaration and which is never rebound after the declaration.
fn Stable(
	E:&Expression,

	Free:&[String],

	Hazards:&Hazards,

	DeclEnd:u32,
) -> bool {
	match E {
		Expression::StringLiteral(_)
		| Expression::NumericLiteral(_)
		| Expression::BooleanLiteral(_)
		| Expression::NullLiteral(_)
		| Expression::BigIntLiteral(_)
		| Expression::RegExpLiteral(_) => true,

		Expression::TemplateLiteral(Template) => {
			Template.expressions.is_empty()
		},

		Expression::Identifier(_) => {
			Free.iter().all(|Name| {
				let Bindings = Hazards
					.Bindings
					.iter()
					.filter(|(Each, _)| Each == Name)
					.count();

				let Written = Hazards
					.Writes
					.iter()
					.any(|(Each, Span)| Each == Name && Span.start > DeclEnd);

				Bindings == 1 && !Written
			})
		},

		Expression::ParenthesizedExpression(Inner) => {
			Stable(&Inner.expression, Free, Hazards, DeclEnd)
		},

		// A pure read whose base is never used after the declaration cannot
		// change either: moving the read into the loop or closure is safe.
		_ => {
			Pure(E)
				&& Free.iter().all(|Name| {
					let Bindings = Hazards
						.Bindings
						.iter()
						.filter(|(Each, _)| Each == Name)
						.count();

					let Referenced = Hazards.Refs.iter().any(|(Each, Span)| {
						Each == Name && Span.start > DeclEnd
					});

					Bindings == 1 && !Referenced
				})
		},
	}
}

/// The names a pass may not move a read past: every rebinding of a symbol and
/// every binding declaration that could shadow a free name of an initialiser.
struct Hazards {
	/// Assignment and update targets of every symbol, by name and span.
	Writes:Vec<(String, Span)>,

	/// Every declaration of a symbol, by name and span.
	Bindings:Vec<(String, Span)>,

	/// Every reference to a symbol, by name and span.
	Refs:Vec<(String, Span)>,
}

/// Collect every write target and every binding declaration in the program.
fn CollectHazards(Semantic:&oxc_semantic::Semantic<'_>) -> Hazards {
	let Scoping = Semantic.scoping();

	let Nodes = Semantic.nodes();

	let mut Writes:Vec<(String, Span)> = Vec::new();

	let mut Bindings:Vec<(String, Span)> = Vec::new();

	let mut Refs:Vec<(String, Span)> = Vec::new();

	for SymbolId in Scoping.symbol_ids() {
		let Name = Scoping.symbol_name(SymbolId).to_string();

		let Declaration = Nodes.get_node(Scoping.symbol_declaration(SymbolId));

		Bindings.push((Name.clone(), Declaration.span()));

		for ReferenceID in Scoping.get_resolved_reference_ids(SymbolId) {
			let Reference = Scoping.get_reference(*ReferenceID);

			let Span = Semantic.reference_span(Reference);

			Refs.push((Name.clone(), Span));

			match Reference.is_write() {
				true => Writes.push((Name.clone(), Span)),

				false => {},
			}
		}
	}

	for (Name, References) in Scoping.root_unresolved_references().iter() {
		for ReferenceID in References.iter() {
			let Reference = Scoping.get_reference(*ReferenceID);

			let Span = Semantic.reference_span(Reference);

			Refs.push((Name.to_string(), Span));

			match Reference.is_write() {
				true => Writes.push((Name.to_string(), Span)),

				false => {},
			}
		}
	}

	Hazards { Writes, Bindings, Refs }
}

/// Whether the initialiser must be parenthesised where the read sits: only
/// an operator-like initialiser in an operand position needs the wrap.
fn NeedsParens(
	Nodes:&AstNodes,

	RefNodeID:NodeId,

	RefSpan:Span,

	E:&Expression,
) -> bool {
	let Parent = Nodes.parent_kind(RefNodeID);

	let Tight = matches!(
		Parent,
		AstKind::BinaryExpression(_)
			| AstKind::LogicalExpression(_)
			| AstKind::ConditionalExpression(_)
			| AstKind::UnaryExpression(_)
			| AstKind::UpdateExpression(_)
			| AstKind::AwaitExpression(_)
			| AstKind::YieldExpression(_)
			| AstKind::StaticMemberExpression(_)
			| AstKind::ComputedMemberExpression(_)
			| AstKind::PrivateFieldExpression(_)
			| AstKind::TaggedTemplateExpression(_)
			| AstKind::TSAsExpression(_)
			| AstKind::TSSatisfiesExpression(_)
			| AstKind::TSNonNullExpression(_)
			| AstKind::TSTypeAssertion(_)
	);

	let Callee = match Parent {
		AstKind::CallExpression(Call) => Call.callee.span() == RefSpan,

		AstKind::NewExpression(New) => New.callee.span() == RefSpan,

		_ => false,
	};

	match E {
		Expression::ArrowFunctionExpression(_)
		| Expression::FunctionExpression(_)
		| Expression::ClassExpression(_) => {
			Tight || Callee || matches!(Parent, AstKind::ExpressionStatement(_))
		},

		Expression::ObjectExpression(_) => {
			Tight
				|| matches!(
					Parent,
					AstKind::ExpressionStatement(_)
						| AstKind::ArrowFunctionExpression(_)
				)
		},

		Expression::SequenceExpression(_) => true,

		Expression::BinaryExpression(_)
		| Expression::LogicalExpression(_)
		| Expression::ConditionalExpression(_)
		| Expression::AssignmentExpression(_)
		| Expression::AwaitExpression(_)
		| Expression::YieldExpression(_) => Tight || Callee,

		_ => false,
	}
}

/// The node counter behind the size ceiling.
struct Counter {
	Nodes:usize,
}

impl<'a> Visit<'a> for Counter {
	fn enter_node(&mut self, _Kind:AstKind<'a>) { self.Nodes += 1; }
}

/// The byte range of the contiguous comment lines directly above `Start`,
/// when the line directly above is a comment; `None` otherwise.
fn Leading(Source:&str, Start:usize) -> Option<(usize, usize)> {
	let Head = Source.get(..Start)?;

	let LineStart = Head.rfind('\n').map(|Index| Index + 1).unwrap_or(0);

	let mut BlockStart = LineStart;

	let mut Cursor = LineStart;

	let mut Found = false;

	while Cursor > 0 {
		let PrevEnd = Cursor - 1;

		let PrevStart = Head
			.get(..PrevEnd)?
			.rfind('\n')
			.map(|Index| Index + 1)
			.unwrap_or(0);

		let Line = Source.get(PrevStart..PrevEnd)?;

		let Trimmed = Line.trim();

		match Trimmed.is_empty() {
			true => break,

			false => {},
		}

		match Trimmed.starts_with("//")
			|| Trimmed.starts_with("/*")
			|| Trimmed.starts_with('*')
			|| Trimmed.ends_with("*/")
		{
			true => {
				Found = true;

				BlockStart = PrevStart;

				Cursor = PrevStart;
			},

			false => break,
		}
	}

	match Found {
		true => Some((BlockStart, LineStart)),

		false => None,
	}
}

/// Whether the read is the name an export exports rather than an ordinary
/// read: splicing the initialiser into `export { X }` or `export default X`
/// rewrites it into invalid syntax (`export { 1 }`). A read inside an
/// exported declaration's initialiser (`export const Y = X`) is ordinary.
fn Exported(Nodes:&AstNodes, ID:NodeId) -> bool {
	matches!(
		Nodes.parent_kind(ID),
		AstKind::ExportSpecifier(_) | AstKind::ExportDefaultDeclaration(_)
	)
}

/// Whether the read sits inside a loop or a closure below the declaration's
/// block.
fn Escapes<'a>(Nodes:&AstNodes<'a>, Start:NodeId, Stop:NodeId) -> bool {
	for Node in Nodes.ancestors(Start) {
		match Node.id() == Stop {
			true => return false,

			false => {},
		}

		match Node.kind() {
			AstKind::ArrowFunctionExpression(_)
			| AstKind::Function(_)
			| AstKind::ForStatement(_)
			| AstKind::ForInStatement(_)
			| AstKind::ForOfStatement(_)
			| AstKind::WhileStatement(_)
			| AstKind::DoWhileStatement(_) => return true,

			_ => {},
		}
	}

	true
}

/// The byte range to delete for a statement: the whole line when only
/// whitespace surrounds it, otherwise the statement alone.
fn LineRange(Source:&str, Span:Span) -> (usize, usize) {
	let Bytes = Source.as_bytes();

	let Start = Span.start as usize;

	let End = Span.end as usize;

	let mut LineStart = Start;

	while LineStart > 0 && Bytes[LineStart - 1] != b'\n' {
		LineStart -= 1;
	}

	let mut LineEnd = End;

	while LineEnd < Bytes.len() && Bytes[LineEnd] != b'\n' {
		LineEnd += 1;
	}

	let Alone = Source.get(LineStart..Start).unwrap_or("").trim().is_empty()
		&& Source.get(End..LineEnd).unwrap_or("").trim().is_empty();

	match Alone {
		true => {
			let mut After = match LineEnd < Bytes.len() {
				true => LineEnd + 1,

				false => LineEnd,
			};

			// Swallow one following blank line so the deletion leaves no gap.
			let mut Next = After;

			while Next < Bytes.len()
				&& (Bytes[Next] == b' ' || Bytes[Next] == b'\t')
			{
				Next += 1;
			}

			match Next < Bytes.len() && Bytes[Next] == b'\n' {
				true => After = Next + 1,

				false => {},
			}

			(LineStart, After)
		},

		false => (Start, End),
	}
}

/// The byte range of one declarator inside a multi-declarator statement,
/// including its separator comma.
fn DeclaratorRange(Source:&str, Span:Span) -> Option<(usize, usize)> {
	let Bytes = Source.as_bytes();

	let Start = Span.start as usize;

	let End = Span.end as usize;

	let mut After = End;

	while After < Bytes.len() && (Bytes[After] == b' ' || Bytes[After] == b'\t')
	{
		After += 1;
	}

	match After < Bytes.len() && Bytes[After] == b',' {
		true => {
			After += 1;

			while After < Bytes.len()
				&& (Bytes[After] == b' ' || Bytes[After] == b'\t')
			{
				After += 1;
			}

			return Some((Start, After));
		},

		false => {},
	}

	let mut Before = Start;

	while Before > 0
		&& (Bytes[Before - 1] == b' ' || Bytes[Before - 1] == b'\t')
	{
		Before -= 1;
	}

	match Before > 0 && Bytes[Before - 1] == b',' {
		true => Some((Before - 1, End)),

		false => None,
	}
}

/// Apply the edits, refusing an overlapping pair.
fn Apply(
	Source:&str,

	Edits:Vec<(usize, usize, String)>,
) -> Result<String, String> {
	let mut Sorted = Edits;

	Sorted.sort_by_key(|Each| Each.0);

	Hosted::Text::Splice::Fn(Source, &Sorted)
}

#[cfg(test)]
mod Tests {
	use super::*;

	/// Run the script inliner on one TypeScript snippet.
	fn Run(Source:&str) -> Option<String> {
		crate::TypeScript::Fn(
			Source,
			"Test.ts",
			&crate::Options::Struct::Default(),
		)
		.expect("transform")
		.0
	}

	/// An impure initialiser does not move past an intervening statement.
	#[test]
	fn LoaderLoopKept() {
		let Source = r#"function f() {
	const _t0 = performance.now();
	console.log("start");
	console.log("done in " + (performance.now() - _t0));
}"#;

		assert!(Run(Source).is_none(), "impure read after another statement");
	}

	/// An impure initialiser used first in the next statement is inlined.
	#[test]
	fn AdjacentFirstInlined() {
		let Source = r#"function f(Here: string) {
	const Name = process.platform === "win32" ? "Rest.exe" : "Rest";
	return join(Here, Name);
}"#;

		let Out = Run(Source).expect("inlined");

		assert!(Out.contains("join(Here, process.platform"));
	}

	/// A free name mentioned before the read refuses the splice.
	#[test]
	fn CollisionBeforeReadKept() {
		let Source = r#"function f(A: any) {
	const X = A.b;
	g(A, X);
}"#;

		assert!(Run(Source).is_none(), "A is read before X");
	}

	/// A member read does not move past an intervening statement.
	#[test]
	fn MemberReadPastStatementKept() {
		let Source = r#"function f() {
	const X = obj.a;
	mutate();
	use(X);
}"#;

		assert!(Run(Source).is_none(), "member read must stay adjacent");
	}

	/// A template literal with an expression is impure and stays adjacent.
	#[test]
	fn TemplateWithExpressionKept() {
		let Source = r#"function f() {
	const X = `a${g()}`;
	h();
	use(X);
}"#;

		assert!(Run(Source).is_none(), "template with expression is impure");
	}

	/// A typed binding carries its annotation into the replacement.
	#[test]
	fn TypedConstCarriesAnnotation() {
		let Source = "function f() { const X: number = 5; g(X); }\n";

		let Out = Run(Source).expect("inlined");

		assert!(Out.contains("(5 satisfies number)"), "got: {Out}");
	}

	/// A binding whose only read is an export specifier is not inlined:
	/// `export { 1 }` is not valid syntax.
	#[test]
	fn ExportedSpecifierKept() {
		let Source = "var X = 1; export { X };\n";

		assert!(Run(Source).is_none(), "export specifier read must not inline");
	}

	/// An aliased export specifier is the same case as a plain one.
	#[test]
	fn ExportedAliasKept() {
		let Source = "const X = 1; export { X as default };\n";

		assert!(Run(Source).is_none(), "export alias read must not inline");
	}

	/// A default export by name is skipped as well.
	#[test]
	fn ExportedDefaultKept() {
		let Source = "const X = 1; export default X;\n";

		assert!(Run(Source).is_none(), "default export read must not inline");
	}

	/// A read inside an exported declaration's initialiser is ordinary.
	#[test]
	fn ExportInitialiserInlined() {
		let Source = "const Intern = 42;\nexport const Export = Intern;\n";

		let Out = Run(Source).expect("inlined");

		assert!(Out.contains("export const Export = 42;"), "got: {Out}");
	}

	/// A single-use function declaration is inlined as an arrow at its call.
	#[test]
	fn FunctionCallInlined() {
		let Source = "function Double(A: number): number {\n	return A * 2;\n}\nconst Out = Double(3);\n";

		let Out = Run(Source).expect("inlined");

		assert!(!Out.contains("function Double"), "declaration kept: {Out}");

		assert!(Out.contains("(A: number): number =>"), "got: {Out}");

		assert!(Out.contains(")(3)"), "call args kept: {Out}");
	}

	/// An async function keeps its async arrow.
	#[test]
	fn AsyncFunctionInlined() {
		let Source = "async function Load(): Promise<number> {\n	return 1;\n}\nconst Out = Load();\n";

		let Out = Run(Source).expect("inlined");

		assert!(Out.contains("async (): Promise<number> =>"), "got: {Out}");
	}

	/// A body that reads `this` cannot move into an arrow.
	#[test]
	fn ThisFunctionKept() {
		let Source =
			"function F(): number {\n	return this.X;\n}\nconst Out = F();\n";

		assert!(Run(Source).is_none(), "this body must not inline");
	}

	/// A recursive function is not inlined into itself.
	#[test]
	fn RecursiveFunctionKept() {
		let Source =
			"function F(): number {\n	return F();\n}\nconst Out = F();\n";

		assert!(Run(Source).is_none(), "recursive call must not inline");
	}

	/// An exported function keeps its name.
	#[test]
	fn ExportedFunctionKept() {
		let Source =
			"export function F(): number {\n	return 1;\n}\nconst Out = F();\n";

		assert!(Run(Source).is_none(), "exported function must not inline");
	}

	/// An arrow initialiser called at its use site is parenthesised.
	#[test]
	fn ArrowCalleeParenthesised() {
		let Source =
			"const F = (X: number) => X + 1;\nexport const Y = F(2);\n";

		let Out = Run(Source).expect("inlined");

		assert!(Out.contains("((X: number) => X + 1)(2)"), "got: {Out}");
	}

	/// An object initialiser read through a member expression is parenthesised
	/// so it stays an expression rather than a block.
	#[test]
	fn ObjectMemberParenthesised() {
		let Source = "const O = { A: 1 };\nexport const Y = O.A;\n";

		let Out = Run(Source).expect("inlined");

		assert!(Out.contains("({ A: 1 }).A"), "got: {Out}");
	}

	/// A tagged template used once is inlined into the next statement.
	#[test]
	fn TaggedTemplateInlined() {
		let Source = "const Value = tag`x`;\nexport const Out = Value;\n";

		let Out = Run(Source).expect("inlined");

		assert!(Out.contains("export const Out = tag`x`;"), "got: {Out}");
	}

	/// A JSX element used once is inlined in a `.tsx` file.
	#[test]
	fn JSXInlined() {
		let Source = "const Element = <div />;\nexport const View = Element;\n";

		let Out = crate::TypeScript::Fn(
			Source,
			"Test.tsx",
			&crate::Options::Struct::Default(),
		)
		.expect("transform")
		.0
		.expect("inlined");

		assert!(Out.contains("export const View = <div />;"), "got: {Out}");
	}

	/// A free name rebound between the declaration and the read keeps the
	/// binding: the snapshot value is not what the name reads later.
	#[test]
	fn MutatedFreeNameKept() {
		let Source = "let A = 1;\nconst X = A;\nA = 2;\nexport const Y = X;\n";

		assert!(Run(Source).is_none(), "rebound free name must not inline");
	}

	/// A free name shadowed by an inner declaration before the read keeps the
	/// binding: the inlined read would resolve to the shadow.
	#[test]
	fn ShadowedFreeNameKept() {
		let Source = "const A = 1;\nconst X = A;\nuse(A);\n{\n	const A = 2;\n	use(X);\n}\n";

		assert!(Run(Source).is_none(), "shadowed free name must not inline");
	}

	/// An unmutated free name is still inlined (the constant itself folds
	/// first, so the read receives the literal).
	#[test]
	fn UnmutatedFreeNameInlined() {
		let Source = "const A = 1;\nconst X = A;\nexport const Y = X;\n";

		let Out = Run(Source).expect("inlined");

		assert!(Out.contains("export const Y = 1;"), "got: {Out}");
	}

	/// A free name captured by a closure is not inlined: the closure would
	/// read the live name instead of the declaration-time value.
	#[test]
	fn ClosureCaptureKept() {
		let Source = "let A = 1;\nconst X = A;\nconst F = () => X;\nA = 2;\nexport const Y = F();\n";

		assert!(Run(Source).is_none(), "closure capture must not inline");
	}

	/// A free name read inside a loop is not inlined when it is rebound.
	#[test]
	fn LoopFreeNameKept() {
		let Source = "let A = 1;\nconst X = A;\nuse(A);\nA = 2;\nfor (let I = 0; I < 2; I++) {\n	use(X);\n}\n";

		assert!(Run(Source).is_none(), "loop free name must not inline");
	}

	/// A name that is never rebound is stable enough to move into a loop.
	#[test]
	fn LoopStableNameInlined() {
		let Source = "const A = 1;\nuse(A);\nconst X = A;\nfor (let I = 0; I < 2; I++) {\n	use(X);\n}\n";

		let Out = Run(Source).expect("inlined");

		assert!(!Out.contains("const X"), "got: {Out}");

		assert!(Out.matches("use(A);").count() >= 2, "got: {Out}");
	}

	/// A field read whose base is never used after the declaration may move
	/// into a loop.
	#[test]
	fn LoopFieldStableInlined() {
		let Source = "const A = { b: 1 };\nuse(A);\nconst X = A.b;\nfor (let I = 0; I < 2; I++) {\n	use(X);\n}\n";

		let Out = Run(Source).expect("inlined");

		assert!(!Out.contains("const X"), "got: {Out}");

		assert!(Out.contains("use(A.b);"), "got: {Out}");
	}

	/// A sequence initialiser is parenthesised in argument position.
	#[test]
	fn SequenceArgumentParenthesised() {
		let Source = "const X = (a(), b);\nuse(X);\n";

		let Out = Run(Source).expect("inlined");

		assert!(Out.contains("use((a(), b))"), "got: {Out}");
	}

	/// A comment inside the declaration outside the carried initialiser keeps
	/// the binding.
	#[test]
	fn DeclarationCommentKept() {
		let Source = "const X /* note */ = 5;\nexport const Y = X;\n";

		assert!(Run(Source).is_none(), "declaration comment must not inline");
	}

	/// A comment between the signature and the body keeps the declaration.
	#[test]
	fn FunctionDeclarationCommentKept() {
		let Source = "function F(A: number) /* why */: number {\n	return A;\n}\nconst Out = F(1);\n";

		assert!(
			Run(Source).is_none(),
			"function signature comment must not inline"
		);
	}

	/// A function used once as a callback is inlined as an arrow argument.
	#[test]
	fn FunctionAsCallbackInlined() {
		let Source = "function Double(N: number): number {\n	return N * 2;\n}\nexport const Out = [1, 2].map(Double);\n";

		let Out = Run(Source).expect("inlined");

		assert!(Out.contains(".map(((N: number): number =>"), "got: {Out}");
	}

	/// A member read of the function object keeps the declaration.
	#[test]
	fn FunctionMemberKept() {
		let Source =
			"function F(): number {\n	return 1;\n}\nexport const N = F.name;\n";

		assert!(Run(Source).is_none(), "function name read must not inline");
	}

	/// A constructed function keeps the declaration: an arrow is not a
	/// constructor.
	#[test]
	fn FunctionConstructedKept() {
		let Source = "function F(): number {\n	return 1;\n}\nexport const X = new F();\n";

		assert!(Run(Source).is_none(), "new target must not inline");
	}

	/// A function exported by name keeps the declaration.
	#[test]
	fn FunctionExportedByNameKept() {
		let Source = "function F(): number {\n	return 1;\n}\nexport { F };\n";

		assert!(Run(Source).is_none(), "exported name must not inline");
	}

	/// A function whose body reads an outer name that the call site's scope
	/// shadows is not inlined: the arrow would resolve to the shadow.
	#[test]
	fn ShadowedFunctionKept() {
		let Source = "const A = 1;\nuse(A);\nfunction F(): number {\n	return A;\n}\nexport function G(): number {\n	const A = 2;\n	return F();\n}\n";

		assert!(
			Run(Source).is_none(),
			"shadowed free name in a function body must not inline"
		);
	}

	/// A leading comment block is carried to the read's line when
	/// `InlineComments` is set.
	#[test]
	fn LeadingCommentCarriedWhenOptIn() {
		let Source = "// why\nconst X = 5;\nexport const Y = X;\n";

		let Options = crate::Options::Struct {
			InlineComments:true,

			..crate::Options::Struct::Default()
		};

		let Out = crate::TypeScript::Fn(Source, "Test.ts", &Options)
			.expect("transform")
			.0
			.expect("inlined");

		assert_eq!(Out, "// why\nexport const Y = 5;\n");
	}

	/// A leading comment block keeps the binding by default.
	#[test]
	fn LeadingCommentKept() {
		let Source = "// why\nconst X = 5;\nexport const Y = X;\n";

		assert!(Run(Source).is_none(), "leading comment must not inline");
	}
}
