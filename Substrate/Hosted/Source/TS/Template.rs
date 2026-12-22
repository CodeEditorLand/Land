//! # Hosted::TS::Template: renders a backtick template literal with ${<Expr>} interpolations between the literal fragments; Literals has one more entry than Exprs
//!
//! ## Contract
//!
//! - `Fn(<Literals>, <Exprs>) -> String`: renders a backtick template literal
//!   with `${<Expr>}` interpolations between the literal fragments; `Literals`
//!   has one more entry than `Exprs`.
//!
//! ## Limits
//!
//! - `Literals` must have one more entry than `Exprs`.

/// Renders a backtick template literal with `${<Expr>}` interpolations between
/// the literal fragments; `Literals` has one more entry than `Exprs`.
pub fn Fn(Literals:&[&str], Exprs:&[String]) -> String {

	let mut Out = String::from("`");

	for (Index, Literal) in Literals.iter().enumerate() {
		Out.push_str(&Escape_Template(Literal));

		if let Some(Expr) = Exprs.get(Index) {
			Out.push_str("${");

			Out.push_str(Expr);

			Out.push('}');
		}
	}

	Out.push('`');

	Out
}

/// Escapes literal text inside a backtick template literal.
fn Escape_Template(Text:&str) -> String {

	let mut Out = String::new();

	let mut Chars = Text.chars().peekable();

	while let Some(Each) = Chars.next() {
		match Each {
			'\\' => Out.push_str("\\\\"),

			'`' => Out.push_str("\\`"),

			'$' if Chars.peek() == Some(&'{') => Out.push_str("\\$"),

			Other => Out.push(Other),
		}
	}

	Out
}
