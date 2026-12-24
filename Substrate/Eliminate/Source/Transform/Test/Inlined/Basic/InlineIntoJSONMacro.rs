//! # Eliminate::Transform::Test::InlineIntoJSONMacro: An identifier token inside a `json!` stream is replaced by the call.

use crate::Contract::Options;

use crate::Transform::Test::Support::Transform::Fn as Transform;
use crate::Transform::Test::Support::Normalise::Fn as Normalise;
use crate::Transform::Test::Support::AssertEliminates::Fn as AssertEliminates;
use crate::Transform::Test::Support::AssertUnchanged::Fn as AssertUnchanged;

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
