//! # Eliminate::Test::Integration::BinaryParens::BinaryExprNoParensInFnArg: Assert a binary initialiser is inlined without parentheses as an argument.

#[test]
fn BinaryExprNoParensInFnArg() {

	crate::Support::TransformSupport::AssertEliminates::Fn(
		"fn f() { let X = A + B; foo(X); }",

		"fn f() { foo(A + B); }",
	);
}
