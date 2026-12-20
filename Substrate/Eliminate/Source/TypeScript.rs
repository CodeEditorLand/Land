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
//! - `MUST` keep an impure initialiser out of a loop, closure or function body
//!   below the declaration (mechanism: `Pure`, `Escapes`).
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

use oxc_semantic::{AstNode, AstNodes, NodeId, SemanticBuilder};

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
/// copied stale. The loop runs until no binding is eligible, and every
/// candidate is checked with the validator before it is accepted: a rewrite
/// that adds an error code the original did not have is refused and the pass
/// stops at the last good text.
fn Run(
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

	for SymbolId in Scoping.symbol_ids() {
		match Scoping.symbol_is_mutated(SymbolId) {
			true => continue,

			false => {},
		}

		let DeclNode = Nodes.get_node(Scoping.symbol_declaration(SymbolId));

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

		let RefNodeId = Reference.node_id();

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

		let mut Counter = Counter { Nodes:0 };

		Counter.visit_expression(Init);

		match Counter.Nodes <= Options.MaxSize {
			true => {},

			false => continue,
		}

		match !Options.InlineComments && LeadingComment(Source, VarDecl.span) {
			true => continue,

			false => {},
		}

		// Like the TypeScript original, a single-use initialiser may move past
		// other statements; an impure one may not move into a loop or a
		// closure, where the move would run it zero or many times.
		match Pure(Init) || !Escapes(Nodes, RefNodeId, GrandNode.id()) {
			true => {},

			false => continue,
		}

		// An impure or non-movable initialiser may only enter the next
		// statement, must be evaluated before earlier effects in it, and must
		// not share a free name with an expression evaluated before the read.
		let Impure = !Pure(Init);

		match Impure || !Movable(Init) {
			true => {
				let ContainerId = Nodes.parent_id(DeclParent.id());

				let Some(Spans) = Statements(&Nodes.kind(ContainerId)) else {
					continue;
				};

				let DeclSpan = Nodes.get_node(DeclParent.id()).span();

				let Some(DeclIndex) =
					Spans.iter().position(|Each| *Each == DeclSpan)

				else {
					continue;
				};

				let Some(UseSpan) =
					EnclosingStatement(Nodes, RefNodeId, ContainerId)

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

				let Free = FreeNames(Init);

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

		let InitSpan = Init.span();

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
				match NeedsParens(Nodes, RefNodeId, Init) {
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

		let Next = Apply(Source, Edits).map_err(|Cause| {
			crate::Error::Enum::Script {
				Path:FilePath.to_string(),

				Source:Cause,
			}
		})?;

		return Ok(Some(Next));
	}

	Ok(None)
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

			AstKind::IdentifierReference(Id) => {
				self.Names.push((Id.name.to_string(), Id.span));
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

/// The span of the statement that contains `Id` inside `Container`.
fn EnclosingStatement(
	Nodes:&AstNodes,

	Id:NodeId,

	Container:NodeId,
) -> Option<Span> {

	for Anc in Nodes.ancestors(Id) {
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

/// Whether the initialiser must be parenthesised where the read sits: only
/// an operator-like initialiser in an operand position needs the wrap.
fn NeedsParens(Nodes:&AstNodes, RefNodeId:NodeId, E:&Expression) -> bool {

	let Operator = matches!(
		E,

		Expression::BinaryExpression(_)
			| Expression::LogicalExpression(_)
			| Expression::ConditionalExpression(_)
			| Expression::AssignmentExpression(_)
			| Expression::SequenceExpression(_)
			| Expression::ArrowFunctionExpression(_)
			| Expression::AwaitExpression(_)
			| Expression::YieldExpression(_)
	);

	match Operator {
		false => false,

		true => {
			matches!(
				Nodes.parent_kind(RefNodeId),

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
			)
		},
	}
}

/// The node counter behind the size ceiling.
struct Counter {

	Nodes:usize,
}

impl<'a> Visit<'a> for Counter {

	fn enter_node(&mut self, _Kind:AstKind<'a>) { self.Nodes += 1; }
}

/// Whether the statement has a comment on the line directly above it.
fn LeadingComment(Source:&str, Span:Span) -> bool {

	let Head = Source.get(..Span.start as usize).unwrap_or("");

	let mut Lines = Head.lines().rev();

	let _ = Lines.next();

	for Line in Lines {
		let Trimmed = Line.trim();

		match Trimmed.is_empty() {
			true => return false,

			false => {},
		}

		match Trimmed.starts_with("//")

			|| Trimmed.starts_with("/*")

			|| Trimmed.starts_with('*')

			|| Trimmed.ends_with("*/")

		{
			true => return true,

			false => return false,
		}
	}

	false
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

	Hosted::Text::Splice(Source, &Sorted)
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
}
