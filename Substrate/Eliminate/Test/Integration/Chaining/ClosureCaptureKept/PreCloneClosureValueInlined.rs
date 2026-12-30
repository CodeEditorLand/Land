//! # Eliminate::Test::Integration::ClosureCaptureKept::PreCloneClosureValueInlined: Assert the result binding inlines while the captured local stays put.

#[test]
fn PreCloneClosureValueInlined() {

	crate::Support::TransformSupport::AssertEliminates::Fn(
		r#"fn f(val: i32) -> i32 {
            let Clone = val.wrapping_add(1);
            let Result = (move || Clone)();
            Result
        }"#,
		r#"fn f(val: i32) -> i32 {
            let Clone = val.wrapping_add(1);
            (move || Clone)()
        }"#,
	);
}
