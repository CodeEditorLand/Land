//! # Eliminate::Test::Integration::StructLiteral::StructFieldsInlined: Assert `let` bindings bound to binary expressions used in struct fields
//!
//! inline.

#[test]
fn StructFieldsInlined() {

	crate::Support::TransformSupport::AssertEliminates::Fn(
		r#"fn make(n: u32) -> Point {
            let X = n * 2;
            let Y = n + 1;
            Point { x: X, y: Y }
        }"#,
		r#"fn make(n: u32) -> Point {
            Point { x: n * 2, y: n + 1 }
        }"#,
	);
}
