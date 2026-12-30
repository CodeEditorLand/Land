//! # LibraryStore::Derived::Schema::Declaration: one derived kind's declared schema
//!
//! ## Contract
//!
//! - `Type` MUST carry the kind, the producer id that declares the schema, its
//!   schema version and the closed set of declared columns; `Tag` MUST render
//!   `Land.Derived.<Kind>/<Version>`.
//! - `Validate` and `Validate_View` MUST refuse a row of another kind, a column
//!   whose name is not declared for the kind, and a declared column whose value
//!   shape is not one of the declared shapes.
//!
//! ## Limits
//!
//! - A declaration lists the allowed columns of a kind, not a required column
//!   set per row: rows of one kind may carry different subsets (for example
//!   `FeatureGraph` node and edge rows).

/// One derived kind's declared schema.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Type {
	/// The derived kind that owns the schema.
	pub Kind:Kind::Enum,

	/// The producer that owns the kind's rows and declares its columns.
	pub Producer:&'static str,

	/// The schema version; the metadata tag is `<base>/<Version>`.
	pub Version:u32,

	/// The closed set of columns a producer may write for the kind.
	pub Columns:&'static [Column::Type],
}

impl Type {
	/// The metadata schema tag: `Land.Derived.<Kind>/<Version>`.
	pub fn Tag(&self) -> String {
		format!("Land.Derived.{}/{}", self.Kind.Name(), self.Version)
	}

	/// The declared column with the given name, when one exists.
	pub fn Find(&self, Name:&str) -> Option<&'static Column::Type> {
		self.Columns.iter().find(|Each| Each.Name == Name)
	}

	/// Validate one row against this declaration.
	pub fn Validate(&self, Row:&Row::Type) -> Result<(), String> {
		if Row.Kind != self.Kind {
			return Err(format!(
				"derived row `{}` belongs to kind `{}`, not `{}`",
				Row.Key,
				Row.Kind.Name(),
				self.Kind.Name()
			));
		}

		for Each in &Row.Values {
			let Some(Declared) = self.Find(Each.Name.as_str()) else {
				return Err(format!(
					"derived kind `{}` row `{}` has undeclared column `{}`",
					self.Kind.Name(),
					Row.Key,
					Each.Name
				));
			};

			let Value_Shape = Shape::Of(&Each.Value);

			if !Declared.Shapes.contains(&Value_Shape) {
				let Allowed = Declared
					.Shapes
					.iter()
					.map(|One| Shape::Name(*One))
					.collect::<Vec<_>>()
					.join("|");

				return Err(format!(
					"derived kind `{}` row `{}` column `{}` has shape `{}`, declared `{Allowed}`",
					self.Kind.Name(),
					Row.Key,
					Each.Name,
					Shape::Name(Value_Shape)
				));
			}
		}

		Ok(())
	}

	/// Validate one borrowed row view against this declaration.
	pub fn Validate_View(&self, Row:&Codec::View<'_>) -> Result<(), String> {
		if Row.Kind != self.Kind {
			return Err(format!(
				"derived row `{}` belongs to kind `{}`, not `{}`",
				Row.Key,
				Row.Kind.Name(),
				self.Kind.Name()
			));
		}

		for Each in &Row.Values {
			let Some(Declared) = self.Find(Each.Name) else {
				return Err(format!(
					"derived kind `{}` row `{}` has undeclared column `{}`",
					self.Kind.Name(),
					Row.Key,
					Each.Name
				));
			};

			let Value_Shape = Shape::Of_View(&Each.Value);

			if !Declared.Shapes.contains(&Value_Shape) {
				let Allowed = Declared
					.Shapes
					.iter()
					.map(|One| Shape::Name(*One))
					.collect::<Vec<_>>()
					.join("|");

				return Err(format!(
					"derived kind `{}` row `{}` column `{}` has shape `{}`, declared `{Allowed}`",
					self.Kind.Name(),
					Row.Key,
					Each.Name,
					Shape::Name(Value_Shape)
				));
			}
		}

		Ok(())
	}
}

use super::{Column, Shape};
use crate::Derived::{Codec, Kind, Row};
