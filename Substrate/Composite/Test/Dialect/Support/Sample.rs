//! # Composite::Test::Dialect::Support::Sample: One valid dialect descriptor.

pub fn Fn() -> Dialect {

	Dialect::New("rest.assembly", "0.1", &["capability", "material"])
}

use Composite::Vocabulary::{
	Dialect::Dialect::DialectDialect as Dialect,
	Version::Version::VersionVersion as Version,
};

use crate::Support::Expected::Fn as Expected;
