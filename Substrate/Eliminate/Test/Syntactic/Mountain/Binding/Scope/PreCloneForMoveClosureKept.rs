//! # Eliminate::Test::Syntactic::PreCloneForMoveClosureKept: Assert a cloned handle moved into a closure is unchanged.

#[test]
fn Fn() {
	assert_unchanged(
		r#"async fn f(AppHandle: AppHandle) {
            let Handle = AppHandle.clone();
            tokio::task::spawn_blocking(move || {
                let _ = Handle.dialog().message("hello").show();
            });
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
