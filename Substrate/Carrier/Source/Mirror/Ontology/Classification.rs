//! # Carrier::Mirror::Ontology::Classification: mirror rows for Interface/Ontology/Classification.ts
//!
//! ## Contract
//!
//! - `Module()` returns the typed mirror row for
//!   `Element/Common/TypeScript/Interface/Ontology/Classification.ts`.
//! - Closed family labels and the MetaType/TypeFamily/TypeCategory mapping
//!   tables read `Carrier::Ontology::Classification` `ALL`/`As_Str`/`Family`/
//!   `MetaType` at generation time; the Structure/Information family name sets
//!   filter the same owner enum.
//!
//! ## Limits
//!
//! - Rows only; no emission or file I/O.

/// The `Interface/Ontology/Classification.ts` mirror row.
pub fn Module() -> Model::Module {
	Model::Module {
		Path: "Element/Common/TypeScript/Interface/Ontology/Classification.ts",
		Header: r#"/**
 * # Common/TypeScript/Interface/Ontology/Classification: closed MetaType/TypeFamily/TypeCategory/TypeRole families.
 *
 * @module Interface/Ontology/Classification
 *
 * ## Contract
 *
 * - Mirrors Rust Carrier::Ontology::Classification: MetaType, TypeFamily and
 *   TypeCategory are closed typed families; classification is metadata/facets,
 *   never an inheritance tree and never a parallel row type.
 * - A type carries multiple families/roles/capabilities; TypeCategoryFamily maps
 *   every concrete category to its canonical family; MetaTypeFamily maps 1:1 by
 *   domain.
 * - Structure family types: Container, Collection, Group, Aggregate, Composite,
 *   Namespace, Repository, Registry, Environment, Scope, Context, Domain,
 *   Enclosure, Storage, Partition, BoundaryContainer.
 * - Information family types: Notice, Notification, Announcement, Alert, Warning,
 *   Advisory, Message, Bulletin, Declaration, Disclosure, Statement, Report,
 *   Reminder, Signal, InformationNotice, SystemNotice, StatusNotice, LegalNotice.
 */"#,
		Imports: vec![],
		Declarations: vec![
			Declare_Family(
				"MetaType",
				"/** Closed meta-type family: the top-level semantic domain of one type descriptor. */",
				"/** Closed MetaType labels in stable order. */",
				Meta_Labels,
				Family_Style::Typed_Object,
			),
			Declare_Record_Map(
				"MetaTypeFamily",
				"/** Canonical type family of one meta-type. */",
				"MetaType",
				Map_Wrapper::Readonly,
				Named("TypeFamily"),
				Meta_Families,
			),
			Declare_Family(
				"TypeFamily",
				"/** Closed type family: the canonical grouping of a type descriptor. */",
				"/** Closed TypeFamily labels in stable order. */",
				Family_Labels,
				Family_Style::Typed_Object,
			),
			Declare_Record_Map(
				"TypeFamilyMetaType",
				"/** Canonical meta-type of one type family. */",
				"TypeFamily",
				Map_Wrapper::Readonly,
				Named("MetaType"),
				Family_Meta_Types,
			),
			Declare_Family(
				"TypeCategory",
				"/** Closed type category: the concrete classification of one type descriptor. */",
				"/** Closed TypeCategory labels in stable order. */",
				Category_Labels,
				Family_Style::Typed_Object,
			),
			Declare_Record_Map(
				"TypeCategoryFamily",
				"/** Canonical family of one concrete type category. */",
				"TypeCategory",
				Map_Wrapper::Readonly,
				Named("TypeFamily"),
				Category_Families,
			),
			Declare_Family(
				"TypeRole",
				"/** Closed type role: what a type plays in the Container/Notice algebra. */",
				"/** Closed TypeRole labels in stable order. */",
				Role_Labels,
				Family_Style::Typed_Object,
			),
			Declare_Label_Set(
				"StructureFamilyTypes",
				"/** Structure-family type names (role/capability labels, not inheritance). */",
				"string",
				Structure_Family,
			),
			Declare_Label_Set(
				"InformationFamilyTypes",
				"/** Information-family type names (role/capability labels, not inheritance). */",
				"string",
				Information_Family,
			),
		],
	}
}

/// Closed meta-type labels from the owner enum in declared order.
fn Meta_Labels() -> Vec<&'static str> {
	crate::Ontology::Classification::MetaType::ALL
		.iter()
		.map(|Each| Each.As_Str())
		.collect()
}

/// MetaType -> TypeFamily from the owner `Family` function.
fn Meta_Families() -> Vec<(&'static str, Map_Value)> {
	crate::Ontology::Classification::MetaType::ALL
		.iter()
		.map(|Each| (Each.As_Str(), Map_Value::Text(Each.Family().As_Str())))
		.collect()
}

/// Closed type family labels from the owner enum in declared order.
fn Family_Labels() -> Vec<&'static str> {
	crate::Ontology::Classification::TypeFamily::ALL
		.iter()
		.map(|Each| Each.As_Str())
		.collect()
}

/// TypeFamily -> MetaType from the owner `MetaType` function.
fn Family_Meta_Types() -> Vec<(&'static str, Map_Value)> {
	crate::Ontology::Classification::TypeFamily::ALL
		.iter()
		.map(|Each| (Each.As_Str(), Map_Value::Text(Each.MetaType().As_Str())))
		.collect()
}

/// Closed type category labels from the owner enum in declared order.
fn Category_Labels() -> Vec<&'static str> {
	crate::Ontology::Classification::TypeCategory::ALL
		.iter()
		.map(|Each| Each.As_Str())
		.collect()
}

/// TypeCategory -> TypeFamily from the owner `Family` function.
fn Category_Families() -> Vec<(&'static str, Map_Value)> {
	crate::Ontology::Classification::TypeCategory::ALL
		.iter()
		.map(|Each| (Each.As_Str(), Map_Value::Text(Each.Family().As_Str())))
		.collect()
}

/// Closed type role labels from the owner enum in declared order.
fn Role_Labels() -> Vec<&'static str> {
	crate::Ontology::Classification::TypeRole::ALL
		.iter()
		.map(|Each| Each.As_Str())
		.collect()
}

/// Structure-family type names in owner declared order.
fn Structure_Family() -> Vec<&'static str> {
	use crate::Ontology::Classification::TypeCategory::Enum;

	crate::Ontology::Classification::TypeCategory::ALL
		.iter()
		.filter(|Each| {
			matches!(
				**Each,
				Enum::Container
					| Enum::Collection
					| Enum::Group
					| Enum::Aggregate
					| Enum::Composite
					| Enum::Namespace
					| Enum::Repository
					| Enum::Registry
					| Enum::Environment
					| Enum::Scope
					| Enum::Context
					| Enum::Domain
					| Enum::Enclosure
					| Enum::Storage
					| Enum::Partition
					| Enum::BoundaryContainer
			)
		})
		.map(|Each| Each.As_Str())
		.collect()
}

/// Information-family type names in owner declared order.
fn Information_Family() -> Vec<&'static str> {
	use crate::Ontology::Classification::TypeCategory::Enum;

	crate::Ontology::Classification::TypeCategory::ALL
		.iter()
		.filter(|Each| {
			matches!(
				**Each,
				Enum::Notice
					| Enum::Notification
					| Enum::Announcement
					| Enum::Alert
					| Enum::Warning
					| Enum::Advisory
					| Enum::Message
					| Enum::Bulletin
					| Enum::Declaration
					| Enum::Disclosure
					| Enum::Statement
					| Enum::Report
					| Enum::Reminder
					| Enum::Signal
					| Enum::InformationNotice
					| Enum::SystemNotice
					| Enum::StatusNotice
					| Enum::LegalNotice
			)
		})
		.map(|Each| Each.As_Str())
		.collect()
}

use crate::Mirror::Model::{self, Declare_Family, Declare_Label_Set, Declare_Record_Map, Family_Style, Map_Value, Map_Wrapper, Named};
