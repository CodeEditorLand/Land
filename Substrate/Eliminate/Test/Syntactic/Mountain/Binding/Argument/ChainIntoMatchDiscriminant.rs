//! # Eliminate::Test::Syntactic::ChainIntoMatchDiscriminant: Assert a macro initialiser used as a match receiver is unchanged.

#[test]
fn Fn() {

	assert_eliminates(
		r#"fn f(Options: &Value) -> MessageKind {
            let DialogType = M!(Options
                .get("type")
                .and_then(Value::as_str)
                .map(|S| S.to_lowercase())
                |> Default);
            let Kind = match DialogType.as_str() {
                "warning" => MessageKind::Warning,
                "error"   => MessageKind::Error,
                _         => MessageKind::Info,
            };
            Kind
        }"#,
		r#"fn f(Options: &Value) -> MessageKind {
            let DialogType = M!(Options
                .get("type")
                .and_then(Value::as_str)
                .map(|S| S.to_lowercase())
                |> Default);
            match DialogType.as_str() {
                "warning" => MessageKind::Warning,
                "error"   => MessageKind::Error,
                _         => MessageKind::Info,
            }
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
