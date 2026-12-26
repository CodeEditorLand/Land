//! # Eliminate::Test::Integration::ClosureCaptureKept::ClosureCaptureKept: Assert a literal capture and the closure binding inline into the call.

#[test]
fn ClosureCaptureKept() {

	crate::Support::TransformSupport::AssertEliminates::Fn(
		"fn f() { let X = 42i32; let F = move || X; call(F); }",

		"fn f() { call(move || 42i32); }",
	);
}
