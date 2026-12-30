//! # Eliminate::Test::Integration::StructLiteral::StructInlined: Assert a `let` bound to a struct literal inlines.

#[test]
fn StructInlined() {

	crate::Support::TransformSupport::AssertEliminates::Fn(
		"fn f() { let Opts = MyOpts { a: 1u32, b: 2u32 }; call(Opts); }",

		"fn f() { call(MyOpts { a: 1u32, b: 2u32 }); }",
	);
}
