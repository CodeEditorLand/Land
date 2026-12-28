//! # Eliminate::Test::Syntactic::OptionBindingIntoMatchScrutinee: Assert a method-chain initialiser used as a match scrutinee is unchanged.

#[test]
fn Fn() {

	assert_eliminates(
		r#"fn f(Response: &Value) -> Result<u64, String> {
            let TermID = Response.get("id").and_then(Value::as_u64);
            match TermID {
                Some(ID) if ID > 0 => Ok(ID),
                _ => Err("invalid id".into()),
            }
        }"#,
		r#"fn f(Response: &Value) -> Result<u64, String> {
            match Response.get("id").and_then(Value::as_u64) {
                Some(ID) if ID > 0 => Ok(ID),
                _ => Err("invalid id".into()),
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
