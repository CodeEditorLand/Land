//! # Eliminate::Transform::Test::MacroAndExprMultiUseKept: A binding read in a macro and in an expression is kept.

#[test]
fn MacroAndExprMultiUseKept() {

	AssertUnchanged(
		r#"fn f() {
			let URI = compute_uri();
			dev_log!("{}", URI);
			let _ = URL::parse(URI);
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
