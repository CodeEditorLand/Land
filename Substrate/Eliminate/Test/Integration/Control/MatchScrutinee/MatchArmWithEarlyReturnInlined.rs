//! # Eliminate::Test::Integration::MatchScrutinee::MatchArmWithEarlyReturnInlined: Assert a `let` bound to a `match` whose arm returns early inlines.

#[test]
fn MatchArmWithEarlyReturnInlined() {

	crate::Support::TransformSupport::AssertEliminates::Fn(
		r#"fn f(x: Option<i32>) -> Result<i32, ()> {
            let Key = match x {
                Some(K) => K,
                None => return Ok(0),
            };
            Ok(Key * 2)
        }"#,
		r#"fn f(x: Option<i32>) -> Result<i32, ()> {
            Ok((match x {
                Some(K) => K,
                None => return Ok(0),
            }) * 2)
        }"#,
	);
}
