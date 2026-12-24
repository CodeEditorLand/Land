//! # Composite::Test::Dialect::Support::Sample: One valid dialect descriptor.

use Composite::Vocabulary::{Dialect::Dialect::Struct as Dialect, Version::Version::Struct as Version};

use crate::Support::Expected::Fn as Expected;

pub fn Fn() -> Dialect {
	Dialect::New("rest.assembly", "0.1", &["capability", "material"])
}
