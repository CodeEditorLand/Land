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

use crate::Contract::Options;

use crate::Transform::Test::Support::Transform::Fn as Transform;
use crate::Transform::Test::Support::Normalise::Fn as Normalise;
use crate::Transform::Test::Support::AssertEliminates::Fn as AssertEliminates;
use crate::Transform::Test::Support::AssertUnchanged::Fn as AssertUnchanged;
