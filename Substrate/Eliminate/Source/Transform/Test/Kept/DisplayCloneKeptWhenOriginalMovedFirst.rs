//! # Eliminate::Transform::Test::DisplayCloneKeptWhenOriginalMovedFirst: The clone helper must stay when the original is moved into a request
//!
//! struct between the declaration and the log line.

#[test]
fn DisplayCloneKeptWhenOriginalMovedFirst() {
	AssertUnchanged(
		r#"
			pub async fn get_file_info(
				request_id: String,

				path: String,
			) -> Result<(), E> {
				let path_display = path.clone();

				client
					.get_file_info(Request::new(FileInfoRequest {
						request_id,
						path,
					}))
					.await?;

				devlog!("{}", path_display, path.clone());

				Ok(())
			}
		"#,
	);
}

use crate::Contract::Options;

use crate::Transform::Test::Support::Transform::Fn as Transform;
use crate::Transform::Test::Support::Normalise::Fn as Normalise;
use crate::Transform::Test::Support::AssertEliminates::Fn as AssertEliminates;
use crate::Transform::Test::Support::AssertUnchanged::Fn as AssertUnchanged;
