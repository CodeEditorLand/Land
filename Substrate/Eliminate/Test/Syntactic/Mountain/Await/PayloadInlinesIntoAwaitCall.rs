//! # Eliminate::Test::Syntactic::PayloadInlinesIntoAwaitCall: Assert an initialiser whose free variable is mentioned only after the read
//!
//! (a `match` arm) inlines, and a `dev_log!` macro read is spliced.

#[test]
fn Fn() {

	assert_eliminates(
		r#"async fn f(uri: &URL) {
            let payload = json!([uri.to_string()]);

            match Send(payload).await {
                Err(error) => {
                    dev_log!("model", "error: {}", uri);
                },

                Ok(_) => {},
            }
        }"#,
		r#"async fn f(uri: &URL) {
            match Send(json!([uri.to_string()])).await {
                Err(error) => {
                    dev_log!("model", "error: {}", uri);
                },

                Ok(_) => {},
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
