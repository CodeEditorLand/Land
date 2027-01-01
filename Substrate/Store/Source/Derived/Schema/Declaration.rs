//! # LibraryStore::Derived::Schema::Declaration: one derived kind's declared schema
//!
//! ## Contract
//!
//! - `SchemaDeclaration` MUST carry the kind, the producer id that declares the
//!   schema, its schema version and the closed set of declared columns; `Tag`
//!   MUST render `Land.Derived.<Kind>/<Version>`.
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
pub struct SchemaDeclaration {
	/// The derived kind that owns the schema.
	pub Kind: Kind::DerivedKindEnum,

	/// The producer that owns the kind's rows and declares its columns.
	pub Producer: &'static str,

	/// The schema version; the metadata tag is `<base>/<Version>`.
	pub Version: u32,

	/// The closed set of columns a producer may write for the kind.
	pub Columns: &'static [Column::SchemaColumnType],
}

impl SchemaDeclaration {
	/// The metadata schema tag: `Land.Derived.<Kind>/<Version>`.
	pub fn Tag(&self) -> String {
		format!("Land.Derived.{}/{}", self.Kind.Name(), self.Version)
	}

	/// The declared column with the given name, when one exists.
	pub fn Find(
		&self,

		Name: &str,
	) -> Option<&'static Column::SchemaColumnType> {
		self.Columns.iter().find(|Each| Each.Name == Name)
	}

	/// Validate one row against this declaration.
	pub fn Validate(&self, Row: &Row::DerivedRowType) -> Result<(), String> {
		if Row.Kind != self.Kind {
			return Err(format!(
				"derived row `{}` belongs to kind `{}`, not `{}`",
				Row.Key,
				Row.Kind.Name(),
				self.Kind.Name()
			));
		}

		for Each in &Row.Values {
			let Value_Shape = Shape::Of(&Each.Value);

			let Some(Declared) = self.Find(Each.Name.as_str()) else {
				if Slot::Is_Declared(Each.Name.as_str()) {
					Slot::Validate_Column(
						Each.Name.as_str(),
						Value_Shape,
						&Row.Key,
					)?;

					continue;
				}

				return Err(format!(
					"derived kind `{}` row `{}` has undeclared column `{}`",
					self.Kind.Name(),
					Row.Key,
					Each.Name
				));
			};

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
	pub fn Validate_View(&self, Row: &Codec::View<'_>) -> Result<(), String> {
		if Row.Kind != self.Kind {
			return Err(format!(
				"derived row `{}` belongs to kind `{}`, not `{}`",
				Row.Key,
				Row.Kind.Name(),
				self.Kind.Name()
			));
		}

		for Each in &Row.Values {
			let Value_Shape = Shape::Of_View(&Each.Value);

			let Some(Declared) = self.Find(Each.Name) else {
				if Slot::Is_Declared(Each.Name) {
					Slot::Validate_Column(Each.Name, Value_Shape, Row.Key)?;

					continue;
				}

				return Err(format!(
					"derived kind `{}` row `{}` has undeclared column `{}`",
					self.Kind.Name(),
					Row.Key,
					Each.Name
				));
			};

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

	/// The canonical Container slot descriptors the kind declares in
	/// `Derived::Schema::All`.
	pub fn Slot_Descriptors(&self) -> Vec<Carrier::SlotDescriptor> {
		let Slot = |Slot: Carrier::Slot::Enum,

		            TypeName: &str,

		            Facet: Carrier::NoticeFacet::Enum| {
			Carrier::SlotDescriptor {
				Slot,

				Type: TypeName.to_string(),

				Required: true,

				Cardinality: 1,

				Facet,
			}
		};

		vec![
			Slot(
				Carrier::Slot::Enum::Identity,
				"NoticeID",
				Carrier::NoticeFacet::Enum::Identity,
			),
			Slot(
				Carrier::Slot::Enum::Body,
				"Derived.Body",
				Carrier::NoticeFacet::Enum::Metadata,
			),
			Slot(
				Carrier::Slot::Enum::Status,
				"NoticeStatus",
				Carrier::NoticeFacet::Enum::Lifecycle,
			),
			Slot(
				Carrier::Slot::Enum::Authority,
				"String",
				Carrier::NoticeFacet::Enum::Security,
			),
			Slot(
				Carrier::Slot::Enum::Rule,
				"RuleFields",
				Carrier::NoticeFacet::Enum::Metadata,
			),
			Slot(
				Carrier::Slot::Enum::Origin,
				"OriginFields",
				Carrier::NoticeFacet::Enum::Version,
			),
			Slot(
				Carrier::Slot::Enum::Measure,
				"ContainerMeasure",
				Carrier::NoticeFacet::Enum::Observation,
			),
			Slot(
				Carrier::Slot::Enum::Context,
				"ContextFields",
				Carrier::NoticeFacet::Enum::Session,
			),
			Slot(
				Carrier::Slot::Enum::Channel,
				"Channel",
				Carrier::NoticeFacet::Enum::Delivery,
			),
			Slot(
				Carrier::Slot::Enum::Link,
				"LinkFields",
				Carrier::NoticeFacet::Enum::Composition,
			),
			Slot(
				Carrier::Slot::Enum::Ability,
				"AbilityFields",
				Carrier::NoticeFacet::Enum::Feature,
			),
			Slot(
				Carrier::Slot::Enum::View,
				"ViewFields",
				Carrier::NoticeFacet::Enum::Presentation,
			),
			Slot(
				Carrier::Slot::Enum::Store,
				"StoreFields",
				Carrier::NoticeFacet::Enum::Knowledge,
			),
			Slot(
				Carrier::Slot::Enum::Layout,
				"LayoutFields",
				Carrier::NoticeFacet::Enum::Buffer,
			),
			Slot(
				Carrier::Slot::Enum::Wire,
				"WireFields",
				Carrier::NoticeFacet::Enum::Compatibility,
			),
			Slot(
				Carrier::Slot::Enum::Shape,
				"ShapeFields",
				Carrier::NoticeFacet::Enum::Metadata,
			),
			Slot(
				Carrier::Slot::Enum::Facets,
				"Vec<FacetRow>",
				Carrier::NoticeFacet::Enum::Facets,
			),
		]
		.into_iter()
		.filter(|Each| All::Slot_Set(self.Kind).contains(&Each.Slot))
		.collect()
	}

	/// Validate one canonical Container row against this declaration for
	/// `Kind`.
	pub fn Validate_Container(
		&self,

		Kind: Kind::DerivedKindEnum,

		Container: &Row::DerivedContainer,
	) -> Result<(), String> {
		let Row = Row::DerivedRowType::From_Container(Kind, Container);

		self.Validate(&Row)?;

		Container.Validate()
	}
}

use super::{All, Column, Shape};
use crate::Derived::{Codec, Kind, Row, Slot};
