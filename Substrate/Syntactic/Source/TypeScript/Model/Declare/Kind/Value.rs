//! # Syntactic::TypeScript::Model::Declare::Kind::Value: Value

impl super::DeclareKindEnum {

	/// Whether a generated value may replace or introduce this declaration.
	pub fn Value(&self) -> bool {
		matches!(self, Kind::Const | Kind::Object | Kind::Array | Kind::Diagram)
	}
}

use crate::TypeScript::Model::{
	Declare::Kind::DeclareKindEnum as Kind,
	Value::ModelValueEnum as Value,
};
