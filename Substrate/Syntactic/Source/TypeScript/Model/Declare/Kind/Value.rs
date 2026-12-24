//! # Syntactic::TypeScript::Model::Declare::Kind::Value: Value

impl super::Enum {
	/// Whether a generated value may replace or introduce this declaration.
	pub fn Value(&self) -> bool {
		matches!(self, Kind::Const | Kind::Object | Kind::Array | Kind::Diagram)
	}
}

use std::collections::BTreeSet;

use crate::TypeScript::Model::Value::Enum as Value;
use crate::TypeScript::Model::Declare::Kind::Enum as Kind;
