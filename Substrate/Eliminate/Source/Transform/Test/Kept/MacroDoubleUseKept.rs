//! # Eliminate::Transform::Test::MacroDoubleUseKept: A binding read twice inside one macro is kept.

#[test]
fn MacroDoubleUseKept() {

	AssertUnchanged(
		r#"fn f() {
			let X = val();
			emit(json!({ "a": X, "b": X }));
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
