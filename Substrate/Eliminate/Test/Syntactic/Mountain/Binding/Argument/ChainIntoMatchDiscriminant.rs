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

use Eliminate::Contract::Options;
use Eliminate::Transform;

use crate::Support::Transform::Fn as transform;
use crate::Support::TransformWith::Fn as transform_with;
use crate::Support::Norm::Fn as norm;
use crate::Support::AssertEliminates::Fn as assert_eliminates;
use crate::Support::AssertUnchanged::Fn as assert_unchanged;
