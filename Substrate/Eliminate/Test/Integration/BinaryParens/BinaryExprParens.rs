//! # Eliminate::Test::Integration::BinaryParens::BinaryExprParens: Assert a binary initialiser is inlined with parentheses in a product.

#[test]
fn BinaryExprParens() {

	crate::Support::TransformSupport::AssertEliminates::Fn(
		"fn f() { let X = A + B; let _ = Y * X; }",

		"fn f() { let _ = Y * (A + B); }",
	);
}
