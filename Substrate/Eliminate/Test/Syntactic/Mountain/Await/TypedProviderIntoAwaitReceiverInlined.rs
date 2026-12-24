//! # Eliminate::Test::Syntactic::TypedProviderIntoAwaitReceiverInlined: Assert a typed provider binding read as the receiver of the awaited call
//!
//! chain itself is inlined with its annotation carried.

#[test]
fn Fn() {
	assert_eliminates(
		r#"async fn f(Environment: &Env) {
            let Provider: Arc<dyn Trait> = Environment.Require();

            match Provider.Send("x").await {
                Ok(_) => {},

                Err(_) => {},
            }
        }"#,
		r#"async fn f(Environment: &Env) {
            match { let Eliminated: Arc<dyn Trait> = Environment.Require(); Eliminated }.Send("x").await {
                Ok(_) => {},

                Err(_) => {},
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
