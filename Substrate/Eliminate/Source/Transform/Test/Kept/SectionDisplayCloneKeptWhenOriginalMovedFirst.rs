//! # Eliminate::Transform::Test::SectionDisplayCloneKeptWhenOriginalMovedFirst: The same move-safety rule keeps a clone helper for a second field.

#[test]
fn SectionDisplayCloneKeptWhenOriginalMovedFirst() {
	AssertUnchanged(
		r#"
			pub async fn get_configuration(
				request_id: String,

				section: String,
			) -> Result<(), E> {
				let section_display = section.clone();

				client
					.get_configuration(Request::new(ConfigurationRequest {
						request_id,
						section,
					}))
					.await?;

				devlog!("{}", section_display, section.clone());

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
