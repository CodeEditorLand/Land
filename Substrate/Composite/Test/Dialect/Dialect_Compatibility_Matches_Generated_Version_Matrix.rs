//! # Composite::Test::Dialect::Dialect_Compatibility_Matches_Generated_Version_Matrix

use Composite::Vocabulary::{Dialect::Dialect::Struct as Dialect, Version::Version::Struct as Version};

use crate::Support::Sample::Fn as Sample;
use crate::Support::Expected::Fn as Expected;

#[test]
fn Fn() {
	let Versions = ["0.1", "0.2", "0.1.0", "0.1.1", "1.0"];

	for Consumer in Versions {
		for Provider in Versions {
			let Left = Dialect::New("rest.assembly", Consumer, &["capability"]);

			let Right =
				Dialect::New("rest.assembly", Provider, &["capability"]);

			assert_eq!(
				Left.Compatible_With(&Right),
				Expected(Consumer, Provider),
				"`{Consumer}` vs `{Provider}`"
			);
		}
	}
}
