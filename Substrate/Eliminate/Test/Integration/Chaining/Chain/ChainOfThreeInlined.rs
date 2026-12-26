//! # Eliminate::Test::Integration::Chain::ChainOfThreeInlined: Assert a three-binding chain collapses to the original constant.

#[test]
fn ChainOfThreeInlined() {

	crate::Support::CompileSupport::AssertEliminatesAndCompiles::Fn(
		"fn f() { let A = 1u32; let B = A; let C = B; use_it(C); }",

		"fn f() { use_it(1u32); }",

		"fn use_it(_: u32) {}",

		"Chain__ChainOfThreeInlined",
	);
}
