//! # Eliminate::Test::Integration::MultiUseKept::MutKept: Assert a mutated binding is unchanged and compiles.

#[test]
fn Fn() {

	crate::Support::CompileSupport::AssertUnchangedAndCompiles::Fn(
		"fn f() { let mut X = 5i32; X += 1; println!(\"{}\", X); }",

		"",

		"MultiUseKept__MutKept",
	);
}
