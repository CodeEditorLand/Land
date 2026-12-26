//! # Eliminate::Test::Integration::CastExpr::CastExprInlined: Assert a cast initialiser passed to a call is inlined.

#[test]
fn CastExprInlined() {

	crate::Support::TransformSupport::AssertEliminates::Fn(
		"fn f() { let Code = 42u64 as i32; app_exit(Code); }",

		"fn f() { app_exit(42u64 as i32); }",
	);
}
