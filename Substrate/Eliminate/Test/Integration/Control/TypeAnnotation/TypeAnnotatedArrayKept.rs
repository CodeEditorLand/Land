//! # Eliminate::Test::Integration::TypeAnnotation::TypeAnnotatedArrayKept: Assert a `let` with an array type annotation inlines with the annotation
//!
//! carried.

#[test]
fn TypeAnnotatedArrayKept() {

	crate::Support::TransformSupport::AssertEliminates::Fn(
		"fn f(B: &[u8]) { let Nonce: [u8; 4] = B[..4].try_into().unwrap(); \
		 use_nonce(Nonce); }",
		"fn f(B: &[u8]) { use_nonce({ let Eliminated: [u8; 4] = \
		 B[..4].try_into().unwrap(); Eliminated }); }",
	);
}
