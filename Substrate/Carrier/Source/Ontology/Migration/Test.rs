//! # Carrier::Ontology::Migration::Test: behavior tests for the typed migration manifest
//!
//! ## Contract
//!
//! - Closed-label round trips, manifest/registry/module validation, canonical
//!   core mappings, descriptor bridge validity, additive summary counts and
//!   negative controls.
//! - Behavioral type-system contracts only; no literal snapshot or count pins.

#[test]
fn Closed_Labels_Round_Trip() {
	for Each in MigrationStatus::Enum::ALL {
		assert_eq!(MigrationStatus::Enum::From_Str(Each.As_Str()), Some(*Each));
	}

	for Each in CompatibilityRequirement::Enum::ALL {
		assert_eq!(
			CompatibilityRequirement::Enum::From_Str(Each.As_Str()),
			Some(*Each)
		);
	}

	for Each in DeclarationKind::Enum::ALL {
		assert_eq!(DeclarationKind::Enum::From_Str(Each.As_Str()), Some(*Each));
	}

	for Each in DeclarationOrigin::Enum::ALL {
		assert_eq!(
			DeclarationOrigin::Enum::From_Str(Each.As_Str()),
			Some(*Each)
		);
	}

	for Each in FieldChange::Enum::ALL {
		assert_eq!(FieldChange::Enum::From_Str(Each.As_Str()), Some(*Each));
	}
}

#[test]
fn Manifest_Validates() {
	assert!(
		Validation::Validate_Manifest().is_ok(),
		"manifest must validate: {:?}",
		Validation::Validate_Manifest().err()
	);

	assert!(Manifest::Iter().next().is_some());
}

#[test]
fn Modules_Validate() {
	assert!(
		Validation::Validate_Modules().is_ok(),
		"modules must validate: {:?}",
		Validation::Validate_Modules().err()
	);

	assert!(Modules::Len() > 0);

	for File in Modules::Iter() {
		assert!(!File.Path.is_empty());

		let mut Seen: Vec<&str> = Vec::new();

		for Name in File.Modules {
			let Text: &str = *Name;

			assert!(!Text.is_empty());

			assert!(!Seen.contains(&Text));

			Seen.push(Text);
		}
	}
}

#[test]
fn Module_Coverage_Validates() {
	let Scope: &[&str] = &["Substrate/Factory/Source/"];

	let Present: Vec<String> = Modules::Iter()
		.filter(|Each| Each.Path.starts_with(Scope[0]))
		.map(|Each| Each.Path.to_string())
		.collect();

	let Present_Refs: Vec<&str> = Present.iter().map(String::as_str).collect();

	let Required = ["Substrate/Factory/Source/Library.rs"];

	assert!(
		Validation::Validate_Module_Coverage(&Required, &Present_Refs, Scope)
			.is_ok(),
		"existing audited module files must be covered by the module inventory"
	);

	let Missing = ["Substrate/Factory/Source/Not_A_Module.rs"];

	assert!(
		Validation::Validate_Module_Coverage(&Missing, &Present_Refs, Scope)
			.is_err(),
		"an uncovered real module file must fail coverage"
	);

	let Reduced: Vec<&str> = Present_Refs
		.iter()
		.copied()
		.filter(|Each| *Each != "Substrate/Factory/Source/Library.rs")
		.collect();

	assert!(
		Validation::Validate_Module_Coverage(&[], &Reduced, Scope).is_err(),
		"an inventory row for a missing file must fail coverage"
	);
}

#[test]
fn Registry_Builds_And_Validates() {
	let Registry = MigrationRegistry::From_Manifest();

	assert_eq!(Registry.Len(), Manifest::Entries().len());

	assert!(
		Registry.Validate().is_ok(),
		"registry must validate: {:?}",
		Registry.Validate().err()
	);

	let Summary = Registry.Summary();

	assert_eq!(Summary.Total, Registry.Len());

	assert!(Summary.Additive());

	assert!(Summary.Is_Complete());

	assert_eq!(Summary.Status_Count(MigrationStatus::Enum::Unclassified), 0);
}

#[test]
fn Canonical_Core_Mappings() {
	let Registry = MigrationRegistry::From_Manifest();

	let Notice = Registry
		.Get("Carrier::ContainerSchema::Notice")
		.expect("canonical Notice entry");

	assert_eq!(Notice.CanonicalName, "Container");

	assert_eq!(
		Notice.Compatibility,
		CompatibilityRequirement::Enum::CanonicalAlias
	);

	assert_eq!(Notice.Status, MigrationStatus::Enum::Migrated);

	let Row = Registry
		.Get("Carrier::ContainerSchema::Row")
		.expect("canonical Row entry");

	assert_eq!(Row.CanonicalName, "Container");

	let Edge = Registry
		.Get("Carrier::RelationModel::Edge")
		.expect("canonical Edge entry");

	assert_eq!(Edge.CanonicalName, "Link");

	let Link = Registry
		.Get("Carrier::RelationModel::Link")
		.expect("canonical Link entry");

	assert_eq!(Link.CanonicalName, "Link");

	let Facet = Registry
		.Get("Carrier::ContainerSchema::Facet")
		.expect("canonical Facet entry");

	assert_eq!(Facet.CanonicalName, "Facet");

	let Container = Registry
		.Find_By_Old_Name("Container")
		.into_iter()
		.find(|Each| Each.CanonicalName == "Container")
		.expect("canonical Container entry");

	assert_eq!(
		Container.Family,
		crate::Ontology::Classification::TypeFamily::Enum::Structure
	);

	assert_eq!(
		Container.Category,
		crate::Ontology::Classification::TypeCategory::Enum::Container
	);

	assert!(
		Registry
			.Find_By_Old_Name("TypeDescriptor")
			.iter()
			.any(|Each| Each.CanonicalName == "TypeDescriptor")
	);
}

#[test]
fn Descriptor_Bridge_Validates() {
	let Registry = MigrationRegistry::From_Manifest();

	let TypeRegistry = Registry.Type_Registry();

	assert_eq!(TypeRegistry.Len(), Registry.Len());

	assert!(
		TypeRegistry.Validate().is_ok(),
		"type registry must validate: {:?}",
		TypeRegistry.Validate().err()
	);

	for Descriptor in TypeRegistry.Descriptors() {
		assert!(!Descriptor.Body.Name.is_empty());

		assert!(!Descriptor.Body.Roles.is_empty());

		assert!(!Descriptor.Body.Capabilities.is_empty());

		assert!(Descriptor.Validate().is_ok());
	}
}

#[test]
fn Negative_Controls() {
	assert!(
		Validation::Validate_Status_Compatibility(
			MigrationStatus::Enum::Unclassified,
			CompatibilityRequirement::Enum::Unchanged
		)
		.is_err()
	);

	assert!(
		Validation::Validate_Status_Compatibility(
			MigrationStatus::Enum::Reviewed,
			CompatibilityRequirement::Enum::DeleteSuperseded
		)
		.is_err()
	);

	assert!(
		Validation::Validate_Status_Compatibility(
			MigrationStatus::Enum::Removed,
			CompatibilityRequirement::Enum::Unchanged
		)
		.is_err()
	);

	assert!(
		Validation::Validate_Status_Compatibility(
			MigrationStatus::Enum::Mapped,
			CompatibilityRequirement::Enum::CanonicalAlias
		)
		.is_ok()
	);

	let Bad = MigrationEntry::Struct {
		ID: "Test::Missing",

		CanonicalName: "Missing",

		OldPath: "Test/Missing.rs",

		NewPath: None,

		Declaration: DeclarationKind::Enum::Struct,

		Origin: DeclarationOrigin::Enum::Authored,

		Classification: "MissingGroup",

		Dependencies: &[],

		Fields: &[],
	};

	assert!(Validation::Validate_Entry(&Bad).is_err());

	let BadField = FieldTransitionRow::Struct {
		OldName: "",

		OldType: "",

		NewName: "",

		NewType: "",

		Change: FieldChange::Enum::Renamed,

		Rationale: "bad",
	};

	assert!(Validation::Validate_Field_Transition(&BadField).is_err());

	let mut Registry = MigrationRegistry::New();

	let Entry = *Manifest::Iter().next().expect("manifest has entries");

	assert!(Registry.Register(Entry).is_ok());

	assert!(Registry.Register(Entry).is_err());
}

#[test]
fn KindSeed_Markers_Have_Manifest_Rows() {
	let Registry = MigrationRegistry::From_Manifest();

	let mut Seen: Vec<String> = Vec::new();

	for Marker in crate::Ontology::KindSeed::Kind_Markers() {
		assert!(
			!Seen.contains(&Marker.TypeID),
			"duplicate KindSeed TypeID {}",
			Marker.TypeID
		);

		Seen.push(Marker.TypeID.clone());

		let Direct = Registry.Get(&Marker.TypeID).is_some();

		let ByModule = Registry
			.Find_By_Old_Name(&Marker.Name)
			.into_iter()
			.any(|Each| Each.OldPath == Marker.Module);

		assert!(
			Direct || ByModule,
			"Kind marker {} ({}) is missing from the migration manifest",
			Marker.TypeID,
			Marker.Name
		);
	}

	assert!(Seen.len() >= 63);
}

use super::{
	Compatibility::CompatibilityRequirement,
	Entry::{
		DeclarationKind,
		DeclarationOrigin,
		FieldChange,
		FieldTransitionRow,
		MigrationEntry,
	},
	Manifest,
	Modules,
	Registry::MigrationRegistry,
	Status::MigrationStatus,
	Validation,
};
