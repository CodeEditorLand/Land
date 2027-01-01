//! # Eliminate::Test::Integration::Chain::ChainInline: Assert a two-binding chain collapses to the original constant.

#[test]
fn ChainInline() {

	crate::Support::CompileSupport::AssertEliminatesAndCompiles::Fn(
		"fn f() { let A = 1u32; let B = A; g(B); }",

		"fn f() { g(1u32); }",

		"fn g(_: u32) {}",

		"Chain__ChainInline",
	);
}
