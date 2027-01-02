//! # Hosted::Derivation::Drift::Finding::ImplDisplay: display one drift finding

impl fmt::Display for super::Struct {
	fn fmt(&self, Formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
		Formatter.write_str(&self.Detail)
	}
}

use std::fmt;
