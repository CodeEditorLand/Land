//! # Eliminate::Transform::Decide::Paren: whether an initialiser needs wrapping
//!
//! ## Contract
//!
//! - `Need(E:&Expr) -> bool`: whether the expression must be parenthesised when
//!   it becomes an operand.
//! - `MUST` return `true` for a binary, range, closure, cast, unary, reference,
//!   `match`, `if`, block, `loop`, `while`, `for`, `unsafe`, `async`, `try`
//!   block, `const`, `let` or assignment expression (mechanism: `matches!`).
//! - `MUST` return `false` for every other form (mechanism: `matches!`).
//!
//! ## Limits
//!
//! - Does not know the position the expression lands in; the caller decides
//!   whether the read sits in an operand position.
//! - Treats an already parenthesised expression (`Expr::Paren`) as needing no
//!   wrap.

/// Whether the expression must be parenthesised when it becomes an operand.
pub fn Need(E:&Expr) -> bool {

	matches!(
		E,

		Expr::Binary(_)
			| Expr::Range(_)
			| Expr::Closure(_)
			| Expr::Cast(_)
			| Expr::Unary(_)
			| Expr::Reference(_)
			| Expr::Match(_)
			| Expr::If(_)
			| Expr::Block(_)
			| Expr::Loop(_)
			| Expr::While(_)
			| Expr::ForLoop(_)
			| Expr::Unsafe(_)
			| Expr::Async(_)
			| Expr::TryBlock(_)
			| Expr::Const(_)
			| Expr::Let(_)
			| Expr::Assign(_)
	)
}

use syn::Expr;
