//! # LibraryStore::Lifecycle::Derived::Eval: evaluate one derived key (`Rail/<id>`, `Position/<family>`)

/// Evaluate one derived key (`Rail/<id>`, `Position/<family>`).
pub fn Fn(Store: &Path, Family: &str, ID: &str) -> Result<Value, String> {
	match Family {
		"Rail" => Rail::Fn(Store, ID),

		"Position" => Position::Fn(Store, ID),

		"Manifest" => Manifest::Fn(Store, ID),

		"Feature" => Feature::Fn(Store, ID),

		_ => Err(format!("eval: `{Family}/{ID}` has no derived evaluator")),
	}
}

use super::*;
