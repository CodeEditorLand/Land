//! # Eliminate::Test::Syntactic::DerefOnceLockIntoJSONMacro: Assert a dereference of a `OnceLock` result used in a macro is unchanged.

#[test]
fn Fn() {

	assert_eliminates(
		r#"fn f() {
            let Dark = *DARK_MODE.get_or_init(detect_dark_mode);
            Ok(json!({ "dark": Dark, "highContrast": false }))
        }"#,
		r#"fn f() {
            Ok(json!({ "dark": (*DARK_MODE.get_or_init(detect_dark_mode)), "highContrast": false }))
        }"#,
	);
}

use Eliminate::{Contract::Options, Transform};

use crate::Support::{
	AssertEliminates::Fn as assert_eliminates,
	AssertUnchanged::Fn as assert_unchanged,
	Norm::Fn as norm,
	Transform::Fn as transform,
	TransformWith::Fn as transform_with,
};
