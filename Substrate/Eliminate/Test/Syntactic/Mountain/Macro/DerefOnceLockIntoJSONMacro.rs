//! # Eliminate::Test::Syntactic::DerefOnceLockIntoJSONMacro: Assert a dereference of a `OnceLock` result used in a macro is unchanged.

use Eliminate::Contract::Options;
use Eliminate::Transform;

use crate::Support::Transform::Fn as transform;
use crate::Support::TransformWith::Fn as transform_with;
use crate::Support::Norm::Fn as norm;
use crate::Support::AssertEliminates::Fn as assert_eliminates;
use crate::Support::AssertUnchanged::Fn as assert_unchanged;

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
