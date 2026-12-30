//! # Eliminate::Test::Integration::BorrowInline::BorrowInlined: Assert a plain borrow initialiser is inlined and the result compiles.

#[test]
fn BorrowInlined() {

	crate::Support::CompileSupport::AssertEliminatesAndCompiles::Fn(
		"fn f() { let X = &FOO; bar(X); }",

		"fn f() { bar(&FOO); }",

		"static FOO: i32 = 0; fn bar(_: &i32) {}",

		"BorrowInline__BorrowInlined",
	);
}
