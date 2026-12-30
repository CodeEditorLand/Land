//! # Eliminate::Test::Integration::TypeAnnotation::TypeAnnotationKept: Assert a `let` with an explicit scalar type annotation inlines with the
//!
//! annotation carried.

#[test]
fn TypeAnnotationKept() {

	crate::Support::TransformSupport::AssertEliminates::Fn(
		"fn f() { let X: i32 = 5; g(X); }",

		"fn f() { g({ let Eliminated: i32 = 5; Eliminated }); }",
	);
}
