//! # Eliminate::Transform::Test::MacroDoubleUseKept: A binding read twice inside one macro is kept.

use crate::Contract::Options;

use crate::Transform::Test::Support::Transform::Fn as Transform;
use crate::Transform::Test::Support::Normalise::Fn as Normalise;
use crate::Transform::Test::Support::AssertEliminates::Fn as AssertEliminates;
use crate::Transform::Test::Support::AssertUnchanged::Fn as AssertUnchanged;

#[test]
fn MacroDoubleUseKept() {
	AssertUnchanged(
		r#"fn f() {
			let X = val();
			emit(json!({ "a": X, "b": X }));
		}"#,
	);
}
