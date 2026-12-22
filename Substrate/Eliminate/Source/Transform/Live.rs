//! # Eliminate::Transform::Live: does every free variable survive
//!
//! ## Contract
//!
//! - `Fn(Initializer:&Expr, StmtsBetween:&[Stmt]) -> bool`: whether every free
//!   identifier the initialiser reads survives `StmtsBetween` to the use site.
//! - `AtUse(Initializer:&Expr, Use:&Stmt) -> bool`: whether the use statement
//!   moves none of the initialiser's free variables before it reads them.
//! - `Captures(Literal:&str, Target:&str) -> bool`: whether a string literal
//!   token's text carries a `{Target}` capture.
//! - `CollidesBefore(Initializer:&Expr, Use:&Stmt, Read:Span) -> bool`: whether
//!   a free identifier of the initialiser also appears in an expression
//!   evaluated before `Read`, so the spliced text would read or move the value
//!   next to an earlier use of it.
//! - `MUST` return `true` when the initialiser has no free identifier or there
//!   are no statements between (mechanism: `match`).
//! - `MUST` treat a by-value use in a call argument, struct field, array,
//!   tuple, return value or `let` right-hand side as a move (mechanism:
//!   `MoveDetector`).
//!
//! ## Limits
//!
//! - Tracks bare paths and macro token names only; a qualified path (`a::b`) is
//!   not tracked.
//! - Treats a bare reference (`&x`) and a `BorrowMethod` receiver as borrows,
//!   not moves; a call argument inside either is still a move. Skips arithmetic
//!   operands in `AtUse` and `CollidesBefore`.
//! - Is conservative: keeping a safe binding is preferred to inlining one whose
//!   free variable has been moved.
//!
//! Implementation detail: `FreeIdentifierCollector`, `CollectFreeIdentifiers`,
//! `CollectTokenNames`, `CollectFormatNames`, `PushName`, `IsMovedInStmts`
//! and `MoveDetector` are the walks this file alone performs.

use proc_macro2::{Group, TokenStream, TokenTree};

use syn::{Expr, Stmt, spanned::Spanned, visit::Visit};

/// Whether every free variable of the initialiser survives to the use site.
pub fn Fn(Initializer:&Expr, StmtsBetween:&[Stmt]) -> bool {

	let FreeVars = CollectFreeIdentifiers(Initializer);

	match FreeVars.is_empty() || StmtsBetween.is_empty() {
		true => return true,

		false => {},
	}

	for Name in &FreeVars {
		match IsMovedInStmts(Name, StmtsBetween, false) {
			true => return false,

			false => {},
		}
	}

	true
}

/// Whether the use statement moves none of the initialiser's free variables.
///
/// A statement evaluates its parts in source order; inlining an initialiser
/// that reads `X` into a struct literal whose earlier field already moved `X`
/// would read the moved value. Arithmetic operands are skipped: `n + 1`
/// reads a `Copy` operand or borrows, it does not move it.
pub fn AtUse(Initializer:&Expr, Use:&Stmt) -> bool {

	let FreeVars = CollectFreeIdentifiers(Initializer);

	for Name in &FreeVars {
		match IsMovedInStmts(Name, std::slice::from_ref(Use), true) {
			true => return false,

			false => {},
		}
	}

	true
}

/// Whether a free identifier of the initialiser also appears in an expression
/// evaluated before `Read`.
///
/// An inlined replacement evaluates at the read site: `g(A, X)` where the
/// initialiser reads `A` moves `A` before the read, while `g(X, A)` or a
/// `match` arm after the scrutinee reads `A` after it and is harmless. Only
/// expressions ending before the read are compared, so a later mention of the
/// same name no longer refuses the splice.
pub fn CollidesBefore(
	Initializer:&Expr,

	Use:&Stmt,

	Read:proc_macro2::Span,
) -> bool {

	let FreeVars = CollectFreeIdentifiers(Initializer);

	match FreeVars.is_empty() {
		true => return false,

		false => {},
	}

	let Start = Read.start();

	let mut Collector =
		BeforeIdentifiers { Names:vec![], Read:(Start.line, Start.column) };

	Collector.visit_stmt(Use);

	FreeVars.iter().any(|Name| Collector.Names.contains(Name))
}

/// The visitor that collects identifiers of expressions ending before the
/// read.
struct BeforeIdentifiers {

	/// Line and column the read begins at.
	Read:(usize, usize),

	/// Every name read before `Read`.
	Names:Vec<String>,
}

impl<'ast> Visit<'ast> for BeforeIdentifiers {

	// Arithmetic operands read or borrow; they do not move or collide.
	fn visit_expr_binary(&mut self, _Node:&'ast syn::ExprBinary) {}

	fn visit_expr_unary(&mut self, _Node:&'ast syn::ExprUnary) {}

	fn visit_expr_path(&mut self, Node:&'ast syn::ExprPath) {
		match Node.qself.is_none() {
			true => {
				match Node.path.get_ident() {
					Some(Identifier) => {
						let End = Node.span().end();

						match (End.line, End.column) <= self.Read {
							true => {
								PushName(
									&Identifier.to_string(),

									&mut self.Names,
								)
							},

							false => {},
						}
					},

					None => {},
				}
			},

			false => {},
		}

		syn::visit::visit_expr_path(self, Node);
	}

	fn visit_expr_macro(&mut self, Node:&'ast syn::ExprMacro) {
		CollectBefore(&Node.mac.tokens, self.Read, &mut self.Names);
	}

	fn visit_stmt_macro(&mut self, Node:&'ast syn::StmtMacro) {
		CollectBefore(&Node.mac.tokens, self.Read, &mut self.Names);
	}
}

/// Collect identifiers and format captures inside tokens that end before the
/// read.
fn CollectBefore(
	Tokens:&TokenStream,

	Read:(usize, usize),

	Out:&mut Vec<String>,
) {

	for Tree in Tokens.clone() {
		match Tree {
			TokenTree::Ident(Identifier) => {
				let End = Identifier.span().end();

				match (End.line, End.column) <= Read {
					true => PushName(&Identifier.to_string(), Out),

					false => {},
				}
			},

			TokenTree::Group(Group) => {
				CollectBefore(&Group.stream(), Read, Out);
			},

			TokenTree::Literal(Literal) => {
				let End = Literal.span().end();

				match (End.line, End.column) <= Read {
					true => {
						CollectFormatNames(&Literal.to_string(), Out);
					},

					false => {},
				}
			},

			_ => {},
		}
	}
}

/// The visitor that collects the bare identifiers an expression reads.
struct FreeIdentifierCollector {

	Identifiers:Vec<String>,
}

impl<'ast> Visit<'ast> for FreeIdentifierCollector {

	fn visit_expr_path(&mut self, Node:&'ast syn::ExprPath) {
		match Node.qself.is_none() {
			true => {
				match Node.path.get_ident() {
					Some(Identifier) => {
						let Name = Identifier.to_string();

						match self.Identifiers.contains(&Name) {
							true => {},

							false => self.Identifiers.push(Name),
						}
					},

					None => {},
				}
			},

			false => {},
		}
	}

	// A call's callee path names a function or constructor, not a value.
	fn visit_expr_call(&mut self, Node:&'ast syn::ExprCall) {
		match &*Node.func {
			Expr::Path(_) => {},

			Other => self.visit_expr(Other),
		}

		for Argument in &Node.args {
			self.visit_expr(Argument);
		}
	}

	// A macro's body is a token stream: its identifiers and format captures
	// are free variables too, even though the AST visitor stops at the macro.
	fn visit_expr_macro(&mut self, Node:&'ast syn::ExprMacro) {
		CollectTokenNames(&Node.mac.tokens, &mut self.Identifiers);
	}

	fn visit_stmt_macro(&mut self, Node:&'ast syn::StmtMacro) {
		CollectTokenNames(&Node.mac.tokens, &mut self.Identifiers);
	}
}

/// Collect the identifiers and format captures inside a macro token stream.
fn CollectTokenNames(Tokens:&TokenStream, Out:&mut Vec<String>) {

	for Tree in Tokens.clone() {
		match Tree {
			TokenTree::Ident(Identifier) => {
				PushName(&Identifier.to_string(), Out);
			},

			TokenTree::Group(Group) => {
				CollectTokenNames(&Group.stream(), Out);
			},

			TokenTree::Literal(Literal) => {
				CollectFormatNames(&Literal.to_string(), Out);
			},

			_ => {},
		}
	}
}

/// Collect the `{Name}` captures inside one string literal token.
fn CollectFormatNames(Literal:&str, Out:&mut Vec<String>) {

	let Trimmed = Literal.trim_start_matches(['r', '#']);

	let Inner =
		match Trimmed.strip_prefix('"').and_then(|Each| Each.strip_suffix('"'))

		{
			Some(Each) => Each,

			None => return,
		};

	let Chars:Vec<char> = Inner.chars().collect();

	let mut Position = 0usize;

	while Position < Chars.len() {
		match Chars[Position] {
			'{' => {
				match Chars.get(Position + 1) {
					Some('{') => {
						Position += 2;

						continue;
					},

					_ => {},
				}

				let mut End = Position + 1;

				let mut Name = String::new();

				while End < Chars.len()

					&& (Chars[End].is_alphanumeric() || Chars[End] == '_')

				{
					Name.push(Chars[End]);

					End += 1;
				}

				match Name.is_empty() {
					true => {},

					false => PushName(&Name, Out),
				}

				Position = End;
			},

			_ => Position += 1,
		}
	}
}

/// Whether a literal token's text carries a `{Name}` capture of `Target`.
pub fn Captures(Literal:&str, Target:&str) -> bool {

	let mut Names = Vec::new();

	CollectFormatNames(Literal, &mut Names);

	Names.iter().any(|Each| Each == Target)
}

/// Add `Name` to `Out` once.
fn PushName(Name:&str, Out:&mut Vec<String>) {

	match Out.iter().any(|Each| Each == Name) {
		true => {},

		false => Out.push(Name.to_string()),
	}
}

/// Every bare identifier the expression reads, in visit order.
fn CollectFreeIdentifiers(E:&Expr) -> Vec<String> {

	let mut Collector = FreeIdentifierCollector { Identifiers:vec![] };

	Collector.visit_expr(E);

	Collector.Identifiers
}

/// Whether `Target` is consumed by value in any of the statements.
///
/// A bare path in a call argument, a struct field, an array element, a tuple
/// element, a return value or a `let` right-hand side transfers ownership.
fn IsMovedInStmts(Target:&str, Stmts:&[Stmt], SkipOperators:bool) -> bool {

	for Statement in Stmts {
		let mut Detector = MoveDetector { Found:false, SkipOperators, Target };

		Detector.visit_stmt(Statement);

		match Detector.Found {
			true => return true,

			false => {},
		}
	}

	false
}

/// The visitor that notices a by-value use of one identifier.
struct MoveDetector<'a> {

	/// The identifier name being watched.
	Target:&'a str,

	/// True once a by-value use has been seen.
	Found:bool,

	/// Whether arithmetic operands are treated as reads rather than moves.
	SkipOperators:bool,
}

impl<'ast> Visit<'ast> for MoveDetector<'ast> {

	fn visit_expr_path(&mut self, Node:&'ast syn::ExprPath) {
		match self.Found {
			true => {},

			false => {
				match Node.qself.is_none() {
					true => {
						match Node.path.get_ident() {
							Some(Identifier) => {
								match Identifier == self.Target {
									true => self.Found = true,

									false => {},
								}
							},

							None => {},
						}
					},

					false => {},
				}
			},
		}
	}

	// `&Target` and `&mut Target` borrow rather than move, but a call argument
	// inside the borrow (`&f(Target)`) still moves the target.
	fn visit_expr_reference(&mut self, Node:&'ast syn::ExprReference) {
		match self.Found {
			true => {},

			false => self.Borrowed(&Node.expr),
		}
	}

	// Arithmetic operands read or borrow; with `SkipOperators` they do not
	// count as moves.
	fn visit_expr_binary(&mut self, Node:&'ast syn::ExprBinary) {
		match self.SkipOperators {
			true => {},

			false => syn::visit::visit_expr_binary(self, Node),
		}
	}

	fn visit_expr_unary(&mut self, Node:&'ast syn::ExprUnary) {
		match self.SkipOperators {
			true => {},

			false => syn::visit::visit_expr_unary(self, Node),
		}
	}

	// A call's callee path is not a value that moves; only its arguments are.
	fn visit_expr_call(&mut self, Node:&'ast syn::ExprCall) {
		match self.Found {
			true => {},

			false => {
				for Argument in &Node.args {
					self.visit_expr(Argument);
				}
			},
		}
	}

	// A borrow-only method receiver is borrowed; any other receiver (a
	// consuming or mutating method) is visited so a move is seen. Arguments
	// are always evaluated and may move the target (`B.send(A).unwrap()`).
	fn visit_expr_method_call(&mut self, Node:&'ast syn::ExprMethodCall) {
		match self.Found {
			true => {},

			false => {
				match super::Splice::BorrowMethod(&Node.method.to_string()) {
					true => self.Borrowed(&Node.receiver),

					false => self.visit_expr(&Node.receiver),
				}

				for Argument in &Node.args {
					self.visit_expr(Argument);
				}
			},
		}
	}
}

impl<'ast> MoveDetector<'ast> {

	/// Visit a borrowed operand: a bare path, field or index chain borrows its
	/// base, while a call or method call inside it is still evaluated and its
	/// arguments may move the target.
	fn Borrowed(&mut self, E:&'ast Expr) {
		match self.Found {
			true => return,

			false => {},
		}

		match E {
			Expr::Path(_) => {},

			Expr::Field(Field) => self.Borrowed(&Field.base),

			Expr::Index(Index) => {
				self.Borrowed(&Index.expr);

				self.visit_expr(&Index.index);
			},

			Expr::Paren(Inner) => self.Borrowed(&Inner.expr),

			Expr::MethodCall(Call) => {
				match super::Splice::BorrowMethod(&Call.method.to_string()) {
					true => self.Borrowed(&Call.receiver),

					false => self.visit_expr(&Call.receiver),
				}

				for Argument in &Call.args {
					self.visit_expr(Argument);
				}
			},

			Expr::Call(Call) => {
				match &*Call.func {
					Expr::Path(_) => {},

					Other => self.visit_expr(Other),
				}

				for Argument in &Call.args {
					self.visit_expr(Argument);
				}
			},

			Expr::Try(Try) => self.Borrowed(&Try.expr),

			Expr::Await(Await) => self.Borrowed(&Await.base),

			Expr::Unary(Unary) => {
				match Unary.op {
					syn::UnOp::Deref(_) => self.Borrowed(&Unary.expr),

					_ => self.visit_expr(E),
				}
			},

			Expr::Reference(Reference) => self.Borrowed(&Reference.expr),

			_ => self.visit_expr(E),
		}
	}
}
