//! # Composite::Test::Dialect::Support::Expected: The documented compatibility rule, used as the matrix oracle.

pub fn Fn(Consumer: &str, Provider: &str) -> bool {
	let Some(Consumer) = Version::Parse(Consumer) else {
		return false;
	};

	let Some(Provider) = Version::Parse(Provider) else {
		return false;
	};

	if Consumer.Major != Provider.Major {
		return false;
	}

	if Consumer.Minor != Provider.Minor {
		return Consumer.Minor < Provider.Minor;
	}

	Consumer.Patch.unwrap_or(0) <= Provider.Patch.unwrap_or(0)
}

use Composite::Vocabulary::{
	Dialect::Dialect::DialectDialect as Dialect,
	Version::Version::VersionVersion as Version,
};

use crate::Support::Sample::Fn as Sample;
