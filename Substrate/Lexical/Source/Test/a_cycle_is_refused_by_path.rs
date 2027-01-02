//! # Lexical::Test::a_cycle_is_refused_by_path: a cycle is refused by path

#[test]
fn Fn() {
	let Why = Fold(
		r#"
		atom Key(Key) = quote { #Input.get(#Key) };
		shape A(X) = X |> B;
		shape B(X) = X |> A;
	"#,
		"A",
	)
	.expect_err("refused");

	assert!(Why.contains("folds into itself"), "{Why}");

	assert!(Why.contains("A -> B -> A"), "{Why}");
}

use crate::{
	Lexeme::Render,
	Pipeline::Compile,
	Test::Support::Fold::Fn as Fold,
};
