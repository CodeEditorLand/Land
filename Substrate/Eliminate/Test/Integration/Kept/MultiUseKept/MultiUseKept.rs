//! # Eliminate::Test::Integration::MultiUseKept::MultiUseKept: Assert a value read by two calls is unchanged and compiles.

#[test]
fn MultiUseKept() {

	crate::Support::CompileSupport::AssertUnchangedAndCompiles::Fn(
		"fn f() { let X = 42i32; bar(X); baz(X); }",

		"fn bar(_: i32) {} fn baz(_: i32) {}",

		"MultiUseKept__MultiUseKept",
	);
}
