//! # Eliminate::Transform::Test::DisplayCloneInlinedWhenOriginalNotMoved: A clone call is impure and kept even when the original is not moved.

use crate::Contract::Options;

use crate::Transform::Test::Support::Transform::Fn as Transform;
use crate::Transform::Test::Support::Normalise::Fn as Normalise;
use crate::Transform::Test::Support::AssertEliminates::Fn as AssertEliminates;
use crate::Transform::Test::Support::AssertUnchanged::Fn as AssertUnchanged;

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
