//! # Eliminate::Transform::Test::DisplayCloneInlinedWhenOriginalNotMoved: A clone call is impure and kept even when the original is not moved.

#[test]
fn DisplayCloneInlinedWhenOriginalNotMoved() {

	AssertUnchanged(
		r#"
			pub async fn log_path(path: String) -> Result<(), E> {
				let path_display = path.clone();

				devlog!("{}", path_display);

				Ok(())
			}
		"#,
	);
}

use crate::{
	Contract::Options,
	Transform::Test::Support::{
		AssertEliminates::Fn as AssertEliminates,
		AssertUnchanged::Fn as AssertUnchanged,
		Normalise::Fn as Normalise,
		Transform::Fn as Transform,
	},
};
