//! # Eliminate::Test::Syntactic::PayloadInlinesIntoAwaitCall: Assert an initialiser whose free variable is mentioned only after the read
//!
//! (a `match` arm) inlines, and a `dev_log!` macro read is spliced.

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
		r#"async fn f(uri: &Url) {
            let payload = json!([uri.to_string()]);

            match Send(payload).await {
                Err(error) => {
                    dev_log!("model", "error: {}", uri);
                },

                Ok(_) => {},
            }
        }"#,
		r#"async fn f(uri: &Url) {
            match Send(json!([uri.to_string()])).await {
                Err(error) => {
                    dev_log!("model", "error: {}", uri);
                },

                Ok(_) => {},
            }
        }"#,
	);
}
