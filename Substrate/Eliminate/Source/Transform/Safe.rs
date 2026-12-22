//! # Eliminate::Transform::Safe: is this initialiser small and sound
//!
//! ## Contract
//!
//! - `Fn(E:&Expr, MaxSize:usize) -> bool`: whether the expression's
//!   expression-node count is at most `MaxSize` and it contains no `unsafe`
//!   block.
//! - `Pure(E:&Expr) -> bool`: whether the expression is a literal, a path, a
//!   field of one, a parenthesised one or a reference to one; any call, index,
//!   temporary, branch or block is impure.
//! - `Movable(E:&Expr) -> bool`: whether the expression may move past an
//!   intervening statement - a literal, a bare path, a parenthesised one or a
//!   reference to one; a field read is not movable because it copies the field
//!   and leaves the base movable.
//! - `Crossable(E:&Expr) -> bool`: whether the expression is a pure read, a
//!   chain of allowlisted pure method calls on one, or a literal
//!   array/tuple/struct of them; `Quiet(E, Stmts) -> bool`: whether the
//!   statements neither write, shadow nor call a non-borrow method on a free
//!   name of the expression (mechanism: `QuietCheck`, `FreeNames`, `Mentions`).
//! - `MUST` count every expression node the visitor reaches (mechanism:
//!   `NodeCounter`).
//! - `MUST` treat an `unsafe` block anywhere in the tree as unsafe (mechanism:
//!   `UnsafeDetector`).
//!
//! ## Limits
//!
//! - Does not check whether a free variable is still live; that is `Live`.
//! - Does not check the position the expression lands in; that is `Paren` and
//!   the caller's borrow flag.
//! - Counts expression nodes only; statements, patterns and types are not
//!   counted.
//!
//! Implementation detail: `NodeCounter`, `NodeCount`, `UnsafeDetector`,
//! `ContainsUnsafe` and `EffectDetector` are the walks this file alone
//! performs.

use syn::{
	Expr,
	Stmt,
	visit::{self, Visit, visit_expr},
};

/// Whether the initialiser is small enough and free of `unsafe`.
pub fn Fn(E:&Expr, MaxSize:usize) -> bool {

	NodeCount(E) <= MaxSize && !ContainsUnsafe(E)
}

/// Whether an expression is a plain name or literal: a variable, const,
/// definition, function item, literal, a field of one, a parenthesised one or
/// a reference to one.
///
/// Anything that calls, indexes, constructs a temporary, branches or opens a
/// block is refused: inlining it can shorten a temporary's lifetime or
/// reorder its effects.
pub fn Pure(E:&Expr) -> bool {

	let mut Detector = EffectDetector { Pure:true };

	Detector.visit_expr(E);

	Detector.Pure
}

/// Whether an initialiser may move past an intervening statement.
///
/// A field read (`A.b`) is excluded even though it is pure: it copies the
/// field while leaving `A` movable, so moving it past a statement that moves
/// `A` reads a moved value. A literal, a bare path or a reference to one may
/// move because the binding itself already owns or borrows what it reads.
pub fn Movable(E:&Expr) -> bool {

	match E {
		Expr::Lit(_) | Expr::Path(_) => true,

		Expr::Paren(Inner) => Movable(&Inner.expr),

		Expr::Reference(Inner) => Movable(&Inner.expr),

		_ => false,
	}
}

/// Whether an expression may be evaluated at a later statement without
/// changing its value: a pure read, a chain of allowlisted pure method calls
/// on one (`A.clone()`, `A.as_str().len()`), or a literal container of them.
pub fn Crossable(E:&Expr) -> bool {

	match E {
		Expr::MethodCall(Call) => {
			super::Splice::PureMethod(&Call.method.to_string())

				&& Crossable(&Call.receiver)
		},

		Expr::Array(Array) => Array.elems.iter().all(Crossable),

		Expr::Tuple(Tuple) => Tuple.elems.iter().all(Crossable),

		Expr::Struct(Struct) => {
			Struct.fields.iter().all(|Field| Crossable(&Field.expr))
		},

		Expr::Paren(Inner) => Crossable(&Inner.expr),

		_ => Pure(E),
	}
}

/// Whether the intervening statements neither write nor shadow a free name of
/// the initialiser.
pub fn Quiet(E:&Expr, Stmts:&[Stmt]) -> bool {

	let mut Names = Vec::new();

	let mut Collector = FreeNames { Names:&mut Names };

	Collector.visit_expr(E);

	let mut Check = QuietCheck { Names:&Names, Quiet:true };

	for Statement in Stmts {
		Check.visit_stmt(Statement);
	}

	Check.Quiet
}

/// Whether the expression mentions one of the names.
fn Mentions(E:&Expr, Names:&[String]) -> bool {

	struct Walker<'a> {
		/// The names to look for.
		Names:&'a [String],

		/// True once one is seen.
		Found:bool,
	}

	impl<'ast> Visit<'ast> for Walker<'_> {
		fn visit_expr_path(&mut self, Node:&'ast syn::ExprPath) {
			if let Some(ID) = Node.path.get_ident() {
				match self.Names.iter().any(|Each| *Each == ID.to_string()) {
					true => self.Found = true,

					false => {},
				}
			}

			visit::visit_expr_path(self, Node);
		}
	}

	let mut Walker = Walker { Names, Found:false };

	Walker.visit_expr(E);

	Walker.Found
}

/// The visitor that collects the free path names of an expression.
struct FreeNames<'a> {

	/// The names seen so far.
	Names:&'a mut Vec<String>,
}

impl<'ast> Visit<'ast> for FreeNames<'_> {

	fn visit_expr_path(&mut self, Node:&'ast syn::ExprPath) {
		if let Some(ID) = Node.path.get_ident() {
			let Name = ID.to_string();

			match self.Names.contains(&Name) {
				true => {},

				false => self.Names.push(Name),
			}
		}

		visit::visit_expr_path(self, Node);
	}
}

/// Whether the initialiser's free names are never mentioned in `Stmts`:
/// moving the read into a loop or closure cannot see a changed value.
pub fn Unused(E:&Expr, Stmts:&[Stmt]) -> bool {

	let mut Names = Vec::new();

	let mut Collector = FreeNames { Names:&mut Names };

	Collector.visit_expr(E);

	let mut Check = MentionCheck { Names:&Names, Used:false };

	for Statement in Stmts {
		Check.visit_stmt(Statement);
	}

	!Check.Used
}

/// The visitor that notices any mention of a protected name.
struct MentionCheck<'a> {

	/// The names to look for.
	Names:&'a [String],

	/// True once one is mentioned.
	Used:bool,
}

impl<'ast> Visit<'ast> for MentionCheck<'_> {

	fn visit_expr_path(&mut self, Node:&'ast syn::ExprPath) {
		if let Some(ID) = Node.path.get_ident() {
			match self.Names.iter().any(|Each| *Each == ID.to_string()) {
				true => self.Used = true,

				false => {},
			}
		}

		visit::visit_expr_path(self, Node);
	}

	fn visit_pat_ident(&mut self, Node:&'ast syn::PatIdent) {
		match self.Names.iter().any(|Each| *Each == Node.ident.to_string()) {
			true => self.Used = true,

			false => {},
		}

		visit::visit_pat_ident(self, Node);
	}

	fn visit_macro(&mut self, Node:&'ast syn::Macro) {
		let Text = Node.tokens.to_string();

		match self.Names.iter().any(|Each| Text.contains(Each.as_str())) {
			true => self.Used = true,

			false => {},
		}

		visit::visit_macro(self, Node);
	}
}

/// The visitor that refuses a statement that writes or shadows a free name.
struct QuietCheck<'a> {

	/// The free names to protect.
	Names:&'a [String],

	/// True while no statement touched a protected name.
	Quiet:bool,
}

impl<'ast> Visit<'ast> for QuietCheck<'_> {

	fn visit_expr_assign(&mut self, Node:&'ast syn::ExprAssign) {
		match Mentions(&Node.left, self.Names) {
			true => {
				self.Quiet = false;

				return;
			},

			false => {},
		}

		visit::visit_expr_assign(self, Node);
	}

	fn visit_expr_binary(&mut self, Node:&'ast syn::ExprBinary) {
		match Node.op {
			syn::BinOp::AddAssign(_)

			| syn::BinOp::SubAssign(_)

			| syn::BinOp::MulAssign(_)

			| syn::BinOp::DivAssign(_)

			| syn::BinOp::RemAssign(_)

			| syn::BinOp::BitXorAssign(_)

			| syn::BinOp::BitAndAssign(_)

			| syn::BinOp::BitOrAssign(_)

			| syn::BinOp::ShlAssign(_)

			| syn::BinOp::ShrAssign(_) => {
				match Mentions(&Node.left, self.Names) {
					true => {
						self.Quiet = false;

						return;
					},

					false => {},
				}
			},

			_ => {},
		}

		visit::visit_expr_binary(self, Node);
	}

	fn visit_expr_method_call(&mut self, Node:&'ast syn::ExprMethodCall) {
		match Mentions(&Node.receiver, self.Names)

			&& !super::Splice::BorrowMethod(&Node.method.to_string())

		{
			true => {
				self.Quiet = false;

				return;
			},

			false => {},
		}

		visit::visit_expr_method_call(self, Node);
	}

	fn visit_expr_reference(&mut self, Node:&'ast syn::ExprReference) {
		match Node.mutability.is_some() && Mentions(&Node.expr, self.Names) {
			true => {
				self.Quiet = false;

				return;
			},

			false => {},
		}

		visit::visit_expr_reference(self, Node);
	}

	fn visit_pat_ident(&mut self, Node:&'ast syn::PatIdent) {
		match self.Names.iter().any(|Each| *Each == Node.ident.to_string()) {
			true => {
				self.Quiet = false;

				return;
			},

			false => {},
		}

		visit::visit_pat_ident(self, Node);
	}

	fn visit_macro(&mut self, Node:&'ast syn::Macro) {
		let Text = Node.tokens.to_string();

		match self.Names.iter().any(|Each| Text.contains(Each.as_str())) {
			true => {
				self.Quiet = false;

				return;
			},

			false => {},
		}

		visit::visit_macro(self, Node);
	}
}

/// The visitor that refuses every expression form that can act, borrow a
/// temporary or fail.
struct EffectDetector {

	Pure:bool,
}

impl<'ast> Visit<'ast> for EffectDetector {

	fn visit_expr(&mut self, Node:&'ast Expr) {
		match self.Pure {
			false => return,

			true => {},
		}

		match Node {
			Expr::Lit(_) | Expr::Path(_) => {},

			Expr::Field(Field) => self.visit_expr(&Field.base),

			Expr::Paren(Paren) => self.visit_expr(&Paren.expr),

			Expr::Reference(Reference) => self.visit_expr(&Reference.expr),

			_ => self.Pure = false,
		}
	}
}

/// The visitor that counts every expression node.
struct NodeCounter {

	Count:usize,
}

impl<'ast> Visit<'ast> for NodeCounter {

	fn visit_expr(&mut self, Node:&'ast Expr) {
		self.Count += 1;

		visit_expr(self, Node);
	}
}

/// How many expression nodes the tree contains.
fn NodeCount(E:&Expr) -> usize {

	let mut Counter = NodeCounter { Count:0 };

	Counter.visit_expr(E);

	Counter.Count
}

/// The visitor that notices an `unsafe` block.
struct UnsafeDetector {

	Found:bool,
}

impl<'ast> Visit<'ast> for UnsafeDetector {

	fn visit_expr_unsafe(&mut self, _Node:&'ast syn::ExprUnsafe) {
		self.Found = true;
	}
}

/// Whether the tree contains an `unsafe` block.
fn ContainsUnsafe(E:&Expr) -> bool {

	let mut Detector = UnsafeDetector { Found:false };

	Detector.visit_expr(E);

	Detector.Found
}

#[cfg(test)]
mod Tests {
	use super::*;

	/// Parse one expression from `Source`.
	fn ParseExpr(Source:&str) -> Expr {
		syn::parse_str(Source).expect("parse expression")
	}

	/// Parse `Source` and return the statements of its first function body.
	fn ParseStmts(Source:&str) -> Vec<Stmt> {
		let File:syn::File = syn::parse_str(Source).expect("parse");

		match &File.items[0] {
			syn::Item::Fn(Found) => Found.block.stmts.clone(),

			_ => vec![],
		}
	}

	/// A literal is within any ceiling and has no `unsafe`.
	#[test]
	fn LiteralIsSafe() {
		assert!(Fn(&ParseExpr("42"), 100));
	}

	/// An `unsafe` block makes the initialiser unsafe.
	#[test]
	fn UnsafeBlockIsNotSafe() {
		assert!(!Fn(&ParseExpr("unsafe { *ptr }"), 100));
	}

	/// A `?` expression has no `unsafe` and fits the ceiling.
	#[test]
	fn QuestionMarkIsSafe() {
		assert!(Fn(&ParseExpr("foo().map_err(|e| e)?"), 100));
	}

	/// An `await` expression has no `unsafe` and fits the ceiling.
	#[test]
	fn AwaitIsSafe() {
		assert!(Fn(&ParseExpr("service.call().await"), 100));
	}

	/// A closure has no `unsafe` and fits the ceiling.
	#[test]
	fn ClosureIsSafe() {
		assert!(Fn(&ParseExpr("|| { 1 + 1 }"), 100));
	}

	/// A struct literal has no `unsafe` and fits the ceiling.
	#[test]
	fn StructLiteralIsSafe() {
		assert!(Fn(&ParseExpr("Opts { a: 1, b: 2 }"), 100));
	}

	/// A macro call has no `unsafe` and fits the ceiling.
	#[test]
	fn MacroCallIsSafe() {
		assert!(Fn(&ParseExpr(r#"json!({ "key": val })"#), 100));
	}

	/// An expression over the node ceiling is refused.
	#[test]
	fn OversizedExprFails() {
		assert!(!Fn(&ParseExpr("a + b + c + d + e + f + g + h"), 5));
	}

	/// A literal is one expression node.
	#[test]
	fn NodeCountLiteral() {
		assert_eq!(NodeCount(&ParseExpr("1")), 1);
	}

	/// A binary expression with two paths is three nodes.
	#[test]
	fn NodeCountBinary() {
		assert_eq!(NodeCount(&ParseExpr("A + B")), 3);
	}

	/// A call with a path callee and two path arguments is four nodes.
	#[test]
	fn NodeCountCall() {
		assert_eq!(NodeCount(&ParseExpr("f(A, B)")), 4);
	}

	/// A free variable is live when no statement sits between.
	#[test]
	fn FreeVarSafeWhenNoStmtsBetween() {
		// `var.clone()` with nothing between declaration and use is safe.
		assert!(crate::Transform::Live::Fn(&ParseExpr("var.clone()"), &[]));
	}

	/// A borrow between declaration and use does not move the variable.
	#[test]
	fn FreeVarSafeWhenVarOnlyBorrowed() {
		// `&var` between the two is a borrow, not a move.
		let Between = ParseStmts("fn f() { let _r = &var; }");

		assert!(crate::Transform::Live::Fn(
			&ParseExpr("var.clone()"),

			&Between
		));
	}

	/// A call that takes the variable by value moves it.
	#[test]
	fn FreeVarUnsafeWhenMovedIntoCall() {
		// A function that takes `x` by value consumes it.
		let Between = ParseStmts("fn f() { g(var); }");

		assert!(!crate::Transform::Live::Fn(
			&ParseExpr("var.clone()"),

			&Between
		));
	}

	/// A struct field shorthand moves the value it names.
	#[test]
	fn FreeVarUnsafeWhenMovedIntoStructField() {
		// A struct field shorthand moves the value it names.
		let Between = ParseStmts("fn f() { let _r = Foo { path }; }");

		assert!(!crate::Transform::Live::Fn(
			&ParseExpr("path.clone()"),

			&Between
		));
	}

	/// Moving a different variable leaves the checked one live.
	#[test]
	fn FreeVarSafeWhenDifferentVarMoved() {
		// A different variable moves; the one under test is untouched.
		let Between = ParseStmts("fn f() { let _r = Foo { other }; }");

		assert!(crate::Transform::Live::Fn(
			&ParseExpr("path.clone()"),

			&Between
		));
	}

	/// A request struct that moves the variable before the log line keeps the
	/// clone out of the inliner.
	#[test]
	fn FreeVarUnsafeWhenMovedIntoRPCRequest() {
		// The request struct moves `path` before the log line reads it.
		let Between = ParseStmts(
			r#"fn f() {
                client
                    .get_file_info(Request::new(FileInfoRequest {
                        request_id,
                        path,
                    }))
                    .await;
            }"#,
		);

		assert!(!crate::Transform::Live::Fn(
			&ParseExpr("path.clone()"),

			&Between
		));
	}
}
