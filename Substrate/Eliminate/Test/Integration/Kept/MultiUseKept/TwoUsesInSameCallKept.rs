//! # Eliminate::Test::Integration::MultiUseKept::TwoUsesInSameCallKept: Assert a value passed twice to one call is unchanged and compiles.

#[test]
fn Fn() {

	crate::Support::CompileSupport::AssertUnchangedAndCompiles::Fn(
		"fn f() { let X = 7u32; double(X, X); }",

		"fn double(_: u32, _: u32) {}",

		"MultiUseKept__TwoUsesInSameCallKept",
	);
}
