//! # Factory::Report::Record::New: build one expansion record
//!
//! ## Contract
//!
//! - `Struct::New(<Word>, <Shape>, <ID>, <Here>, <There>, <Origin>, <Input>,
//!   <Output>) -> Struct`: builds one expansion record.
//!
//! ## Limits
//!
//! - Copies the string fields as given.

impl Struct {

	/// Build one expansion record.
	pub fn New(
		Word:Evidential::Record::Word::Enum::Enum,

		Shape:&str,

		ID:u16,

		Here:&str,

		There:&str,

		Origin:&str,

		Input:&str,

		Output:&str,
	) -> Self {
		Self {
			Here:Here.to_string(),

			ID,

			Input:Input.to_string(),

			Origin:Origin.to_string(),

			Output:Output.to_string(),

			Shape:Shape.to_string(),

			There:There.to_string(),

			Word,
		}
	}
}

use super::Struct;
