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

use Eliminate::Contract::Options;
use Eliminate::Transform;

use crate::Support::Transform::Fn as transform;
use crate::Support::TransformWith::Fn as transform_with;
use crate::Support::Norm::Fn as norm;
use crate::Support::AssertEliminates::Fn as assert_eliminates;
use crate::Support::AssertUnchanged::Fn as assert_unchanged;
