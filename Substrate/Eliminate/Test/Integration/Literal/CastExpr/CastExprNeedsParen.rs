//! # Eliminate::Test::Integration::CastExpr::CastExprNeedsParen: Assert a cast initialiser used in an addition is parenthesised.

#[test]
fn CastExprNeedsParen() {

	crate::Support::TransformSupport::AssertEliminates::Fn(
		"fn f() { let X = 10u64 as u16; let _ = X + 1; }",

		"fn f() { let _ = (10u64 as u16) + 1; }",
	);
}
