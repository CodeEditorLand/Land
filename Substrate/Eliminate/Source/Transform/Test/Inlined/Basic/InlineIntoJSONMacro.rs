//! # Eliminate::Transform::Test::InlineIntoJSONMacro: An identifier token inside a `json!` stream is replaced by the call.

#[test]
fn InlineIntoJSONMacro() {

	AssertEliminates(
		r#"fn f() {
			let DataString = compute_data();
			emit(json!({ "data": DataString }));
		}"#,
		r#"fn f() {
			emit(json!({ "data": compute_data() }));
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
