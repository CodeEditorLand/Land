//! # Eliminate::Transform::Test::MatchScrutineeInlined: The scrutinee of a `match` is evaluated in the outer scope, so a read there is inlined even when an arm pattern binds the same name.

#[test]
fn MatchScrutineeInlined() {

	AssertEliminates(
		r#"fn f() {
			let X = 5;
			match pick(X) {
				Some(X) => g(X),
				None => {}
			}
		}"#,
		r#"fn f() {
			match pick(5) {
				Some(X) => g(X),
				None => {}
			}
		}"#,
	);
}

use crate::{
	Contract::Options,
	Transform::Test::Support::{
		AssertEliminates::Fn as AssertEliminates,
		AssertUnchanged::Fn as AssertUnchanged,
		Normalise::Fn as Normalise,
		Transform::Fn as Transform,
	},
};
