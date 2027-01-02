//! # Composite::Test::Dialect::Dialect_Compatibility_Matches_Generated_Version_Matrix: dialect compatibility matches generated version matrix

#[test]
fn Fn() {
	let Versions = ["0.1", "0.2", "0.1.0", "0.1.1", "1.0"];

	for Consumer in Versions {
		for Provider in Versions {
			assert_eq!(
				Dialect::New("rest.assembly", Consumer, &["capability"])
					.Compatible_With(&Dialect::New(
						"rest.assembly",
						Provider,
						&["capability"]
					)),
				Expected(Consumer, Provider),
				"`{Consumer}` vs `{Provider}`"
			);
		}
	}
}

use Composite::Vocabulary::{
	Dialect::Dialect::DialectDialect as Dialect,
	Version::Version::VersionVersion as Version,
};

use crate::Support::{Expected::Fn as Expected, Sample::Fn as Sample};
