//! # Eliminate::Test::Syntactic::ClosureLocalBindingsInlined: Assert closure-local bindings bound to method chains are unchanged.

#[test]
fn Fn() {

	assert_eliminates(
		r#"fn f(Items: &[Value]) -> Vec<TreeItem> {
            Items
                .iter()
                .map(|Item| {
                    let Handle = Item.get("handle").and_then(Value::as_str).unwrap_or("").to_string();

                    let Label  = Item.get("label").and_then(Value::as_str).unwrap_or("").to_string();

                    TreeItem { handle: Handle, label: Label }
                })
                .collect()
        }"#,
		r#"fn f(Items: &[Value]) -> Vec<TreeItem> {
            Items
                .iter()
                .map(|Item| {
                    let Label = Item.get("label").and_then(Value::as_str).unwrap_or("").to_string();
                    TreeItem { handle: Item.get("handle").and_then(Value::as_str).unwrap_or("").to_string(), label: Label }
                })
                .collect()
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
