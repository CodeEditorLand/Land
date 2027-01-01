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

use Eliminate::{Contract::Options, Transform};

use crate::Support::{
	AssertEliminates::Fn as assert_eliminates,
	AssertUnchanged::Fn as assert_unchanged,
	Norm::Fn as norm,
	Transform::Fn as transform,
	TransformWith::Fn as transform_with,
};
