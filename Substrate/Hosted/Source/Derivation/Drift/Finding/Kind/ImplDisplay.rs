//! # Hosted::Derivation::Drift::Finding::Kind::ImplDisplay: display one finding class

impl fmt::Display for super::Enum {
	fn fmt(&self, Formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
		Formatter.write_str(self.As_Str())
	}
}

use std::fmt;
