//! # Carrier::Ontology::Migration::Test: behavior tests for curated metadata and the derived-inventory join
//!
//! ## Contract
//!
//! - Closed-label round trips, curated manifest validation, legacy module
//!   inventory validation, curated-to-inventory join laws, descriptor bridge
//!   validity, additive summary counts, inventory-only reporting and negative
//!   controls.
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

	for Each in Inventory::Language::Enum::ALL {
		assert_eq!(
			Inventory::Language::Enum::From_Str(Each.As_Str()),
			Some(*Each)
		);
	}

	for Each in Inventory::TestKind::Enum::ALL {
		assert_eq!(
			Inventory::TestKind::Enum::From_Str(Each.As_Str()),
			Some(*Each)
		);
	}
}

#[test]
fn Manifest_Validates() {
	let Curated = Manifest::Curated();

	assert!(
		Validation::Validate_Curated_Rows(&Curated).is_ok(),
		"curated rows must validate: {:?}",
		Validation::Validate_Curated_Rows(&Curated).err()
	);

	assert!(
		Validation::Validate_Curated().is_ok(),
		"curated manifest must validate: {:?}",
		Validation::Validate_Curated().err()
	);

	assert!(Curated.iter().next().is_some());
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

		let mut Seen: Vec<&'static str> = Vec::new();

		for Name in File.Modules {
			let Text: &'static str = *Name;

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
	let Entries = Core_Entries();

	let Snapshot = Snapshot_For(&Entries);

	let (Registry, Report) =
		MigrationRegistry::Join(&Entries, &Snapshot).expect("registry joins");

	assert_eq!(Registry.Len(), Entries.len());

	assert_eq!(Report.Curated, Entries.len());

	assert_eq!(Report.Resolved, Entries.len());

	assert_eq!(Report.Removed, 0);

	assert!(Report.InventoryOnly.is_empty());

	assert!(Registry.Inventory_Only().is_empty());

	assert!(
		Registry.Validate().is_ok(),
		"registry must validate: {:?}",
		Registry.Validate().err()
	);

	let Summary = Registry.Summary();

	assert_eq!(Summary.Total, Registry.Len());

	assert!(Summary.Additive());

	assert!(Summary.Is_Complete());

	assert_eq!(
		Summary.Status_Count(MigrationStatus::Enum::Unclassified),
		0
	);
}

#[test]
fn Canonical_Core_Mappings() {
	let Curated = Manifest::Curated();

	let Notice = Curated
		.iter()
		.copied()
		.find(|Each| Each.ID == "Carrier::ContainerSchema::Notice")
		.expect("canonical Notice entry");

	assert_eq!(Notice.CanonicalName, "Container");

	let Notice_Group =
		Classification::Get(Notice.Classification).expect("Notice classification");

	assert_eq!(
		Notice_Group.Compatibility,
		CompatibilityRequirement::Enum::CanonicalAlias
	);

	assert_eq!(Notice_Group.Status, MigrationStatus::Enum::Migrated);

	let Row = Curated
		.iter()
		.copied()
		.find(|Each| Each.ID == "Carrier::ContainerSchema::Row")
		.expect("canonical Row entry");

	assert_eq!(Row.CanonicalName, "Container");

	let Edge = Curated
		.iter()
		.copied()
		.find(|Each| Each.ID == "Carrier::RelationModel::Edge")
		.expect("canonical Edge entry");

	assert_eq!(Edge.CanonicalName, "Link");

	let Link = Curated
		.iter()
		.copied()
		.find(|Each| Each.ID == "Carrier::RelationModel::Link")
		.expect("canonical Link entry");

	assert_eq!(Link.CanonicalName, "Link");

	let Facet = Curated
		.iter()
		.copied()
		.find(|Each| Each.ID == "Carrier::ContainerSchema::Facet")
		.expect("canonical Facet entry");

	assert_eq!(Facet.CanonicalName, "Facet");

	let Container = Curated
		.iter()
		.copied()
		.find(|Each| Each.Old_Name() == "Container" && Each.CanonicalName == "Container")
		.expect("canonical Container entry");

	let Container_Group =
		Classification::Get(Container.Classification).expect("Container classification");

	assert_eq!(Container_Group.Family, TypeFamily::Enum::Structure);

	assert_eq!(Container_Group.Category, TypeCategory::Enum::Container);

	assert!(Curated
		.iter()
		.any(|Each| Each.Old_Name() == "TypeDescriptor"
			&& Each.CanonicalName == "TypeDescriptor"));
}

#[test]
fn Descriptor_Bridge_Validates() {
	let Entries = Core_Entries();

	let Snapshot = Snapshot_For(&Entries);

	let (Registry, _Report) =
		MigrationRegistry::Join(&Entries, &Snapshot).expect("registry joins");

	let Type_Registry = Registry.Type_Registry();

	assert_eq!(Type_Registry.Len(), Registry.Len());

	assert!(
		Type_Registry.Validate().is_ok(),
		"type registry must validate: {:?}",
		Type_Registry.Validate().err()
	);

	for Descriptor in Type_Registry.Descriptors() {
		assert!(!Descriptor.Body.Name.is_empty());

		assert!(!Descriptor.Body.Roles.is_empty());

		assert!(!Descriptor.Body.Capabilities.is_empty());

		assert!(Descriptor.Validate().is_ok());
	}
}

#[test]
fn Inventory_Validates() {
	let Entries = Core_Entries();

	let Snapshot = Snapshot_For(&Entries);

	assert!(
		Snapshot.Validate().is_ok(),
		"inventory snapshot must validate: {:?}",
		Snapshot.Validate().err()
	);

	let mut Duplicate = Snapshot.clone();

	let First = Duplicate.Declarations[0].clone();

	Duplicate.Declarations.push(First);

	assert!(Duplicate.Validate().is_err());

	let mut Missing_File = Snapshot.clone();

	Missing_File.Files.clear();

	assert!(Missing_File.Validate().is_err());

	let mut Bad_Digest = Snapshot.clone();

	Bad_Digest.Files[0].Digest = String::from("short");

	assert!(Bad_Digest.Validate().is_err());

	let Good_Module = Inventory::ModuleRow::Struct {
		Path: String::from("Test/Source/File.rs"),
		ParentModule: String::from("Parent"),
		Name: String::from("Child"),
		ModulePath: String::from("Parent::Child"),
		Inline: true,
		Target: None,
		Origin: DeclarationOrigin::Enum::Authored,
		Line: 1,
	};

	assert!(Good_Module.Validate().is_ok());

	let mut Bad_Module = Good_Module;

	Bad_Module.Inline = false;

	assert!(Bad_Module.Validate().is_err());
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

	let Bad = CuratedEntry::Struct {
		ID: "Test::Missing",
		CanonicalName: "Missing",
		NewPath: None,
		Classification: "MissingGroup",
		Dependencies: &[],
		Fields: &[],
	};

	assert!(Validation::Validate_Curated_Entry(&Bad).is_err());

	let BadField = FieldTransitionRow::Struct {
		OldName: "",
		OldType: "",
		NewName: "",
		NewType: "",
		Change: FieldChange::Enum::Renamed,
		Rationale: "bad",
	};

	assert!(Validation::Validate_Field_Transition(&BadField).is_err());

	let Good = Curated_Row("Carrier::ContainerSchema::Notice");

	let Snapshot = Snapshot_For(&[Good]);

	let mut Registry = MigrationRegistry::Struct::New();

	assert!(Registry.Register(&Good, &Snapshot.Declarations[0]).is_ok());

	assert!(Registry.Register(&Good, &Snapshot.Declarations[0]).is_err());

	let Empty = Inventory::Snapshot::Struct {
		Files: vec![File_Row("Test/Empty.rs")],
		Modules: Vec::new(),
		Declarations: Vec::new(),
		Tests: Vec::new(),
		..Default::default()
	};

	assert!(MigrationRegistry::Join(&[Good], &Empty).is_err());

	assert!(Rename::Propagation_Map(&[Good], &Empty).is_err());

	let Removed = Manifest::Curated()
		.into_iter()
		.find(|Each| {
			Each.NewPath.is_none()
				&& matches!(
					Classification::Get(Each.Classification).map(|Group| Group.Status),
					Some(MigrationStatus::Enum::Removed)
				)
		})
		.expect("removed row without pin");

	let (Removed_Registry, Removed_Report) = MigrationRegistry::Join(&[Removed], &Empty)
		.expect("unresolved removed row is allowed");

	assert_eq!(Removed_Registry.Len(), 0);

	assert_eq!(Removed_Report.Removed, 1);

	assert_eq!(Removed_Report.Resolved, 0);

	assert!(Rename::Propagation_Map(&[Removed], &Empty).is_ok());

	let Pinned = Manifest::Curated()
		.into_iter()
		.find(|Each| Each.NewPath.is_some())
		.expect("pinned row");

	assert!(MigrationRegistry::Join(&[Pinned], &Empty).is_err());

	let Pin_Entry = CuratedEntry::Struct {
		ID: "Test::Old::Struct",
		CanonicalName: "New",
		NewPath: Some("Test/New.rs"),
		Classification: "CoreContainer",
		Dependencies: &[],
		Fields: &[],
	};

	let New_Declaration = Inventory::DeclarationRow::Struct {
		TypeID: String::from("Test::New::New"),
		Name: String::from("New"),
		Crate: String::from("Test"),
		Module: String::from("New"),
		Path: String::from("Test/New.rs"),
		Declaration: DeclarationKind::Enum::Struct,
		Origin: DeclarationOrigin::Enum::Authored,
		Language: Inventory::Language::Enum::Rust,
		Digest: Digest(),
		Line: 1,
	};

	let Extra_Declaration = Inventory::DeclarationRow::Struct {
		TypeID: String::from("Test::New::Extra"),
		Name: String::from("Extra"),
		..New_Declaration.clone()
	};

	let Pin_Snapshot = Inventory::Snapshot::Struct {
		Files: vec![File_Row("Test/New.rs")],
		Modules: Vec::new(),
		Declarations: vec![New_Declaration, Extra_Declaration],
		Tests: Vec::new(),
		..Default::default()
	};

	let (Pin_Registry, Pin_Report) = MigrationRegistry::Join(&[Pin_Entry], &Pin_Snapshot)
		.expect("NewPath pin resolves by canonical name");

	assert_eq!(Pin_Registry.Len(), 1);

	let Joined = Pin_Registry
		.Get("Test::Old::Struct")
		.expect("joined pinned row");

	assert_eq!(Joined.OldPath.as_str(), "Test/New.rs");

	assert_eq!(Joined.NewPath.as_str(), "Test/New.rs");

	assert_eq!(Joined.Module.as_str(), "New");

	assert_eq!(Pin_Report.InventoryOnly, vec![String::from("Test::New::Extra")]);

	let Rows = Rename::Propagation_Map(&[Pin_Entry], &Pin_Snapshot)
		.expect("propagation rows over resolved curated rows");

	assert_eq!(Rows.len(), 1);

	assert!(Rename::Generate_Rename_Batch("batch", &Rows, 1, 0).is_ok());

	assert!(Rename::Generate_Rename_Batch("batch", &Rows, 2, 1).is_err());

	assert!(Rename::Generate_Rename_Certificate("batch", &Rows, 1, 0).is_ok());

	assert!(Rename::Generate_Rename_Certificate("batch", &Rows, 2, 1).is_err());
}

#[test]
fn KindSeed_Markers_Have_Manifest_Rows() {
	let Curated = Manifest::Curated();

	let mut Seen: Vec<String> = Vec::new();

	for Marker in crate::Ontology::KindSeed::Kind_Markers() {
		assert!(
			!Seen.contains(&Marker.TypeID),
			"duplicate KindSeed TypeID {}",
			Marker.TypeID
		);

		Seen.push(Marker.TypeID.clone());

		let Direct = Curated
			.iter()
			.any(|Each| Each.ID == Marker.TypeID.as_str());

		let ByName = Curated
			.iter()
			.any(|Each| Each.Old_Name() == Marker.Name.as_str());

		assert!(
			Direct || ByName,
			"Kind marker {} ({}) is missing from the curated migration metadata",
			Marker.TypeID,
			Marker.Name
		);
	}

	assert!(Seen.len() >= 63);
}

fn Digest() -> String { "0".repeat(64) }

fn File_Row(Path: &str) -> Inventory::FileRow::Struct {
	Inventory::FileRow::Struct {
		Path: Path.to_string(),
		Crate: String::from("Carrier"),
		ModulePath: String::from("CarrierModel"),
		Language: Inventory::Language::Enum::Rust,
		Origin: DeclarationOrigin::Enum::Authored,
		Digest: Digest(),
		Bytes: 1,
	}
}

fn Declaration_Row(
	Entry: &CuratedEntry::Struct,
	Path: &str,
	Crate: &str,
	Module: &str,
	Declaration: DeclarationKind::Enum,
	Origin: DeclarationOrigin::Enum,
) -> Inventory::DeclarationRow::Struct {
	Inventory::DeclarationRow::Struct {
		TypeID: Entry.ID.to_string(),
		Name: Entry.Old_Name().to_string(),
		Crate: Crate.to_string(),
		Module: Module.to_string(),
		Path: Path.to_string(),
		Declaration,
		Origin,
		Language: Inventory::Language::Enum::Rust,
		Digest: Digest(),
		Line: 1,
	}
}

fn Snapshot_For(Entries: &[CuratedEntry::Struct]) -> Inventory::Snapshot::Struct {
	let Path = "Substrate/Carrier/Source/CarrierModel.rs";

	Inventory::Snapshot::Struct {
		Files: vec![File_Row(Path)],
		Modules: Vec::new(),
		Declarations: Entries
			.iter()
			.map(|Each| {
				Declaration_Row(
					Each,
					Path,
					"Carrier",
					"CarrierModel",
					DeclarationKind::Enum::Struct,
					DeclarationOrigin::Enum::Authored,
				)
			})
			.collect(),
		Tests: Vec::new(),
		..Default::default()
	}
}

fn Curated_Row(ID: &str) -> CuratedEntry::Struct {
	Manifest::Curated()
		.into_iter()
		.find(|Each| Each.ID == ID)
		.unwrap_or_else(|| panic!("missing curated row {ID}"))
}

fn Core_Entries() -> Vec<CuratedEntry::Struct> {
	[
		"Carrier::ContainerSchema::Notice",
		"Carrier::ContainerSchema::Row",
		"Carrier::RelationModel::Edge",
		"Carrier::RelationModel::Link",
		"Carrier::ContainerSchema::Facet",
		"Carrier::ContainerSchema::Container",
		"Carrier::Ontology::Descriptor::TypeDescriptor",
	]
	.iter()
	.map(|ID| Curated_Row(*ID))
	.collect()
}

use super::{
	Classification,
	Compatibility::CompatibilityRequirement,
	CuratedEntry,
	Entry::{
		DeclarationKind,
		DeclarationOrigin,
		FieldChange,
		FieldTransitionRow,
	},
	Inventory,
	Manifest,
	Modules,
	Registry::MigrationRegistry,
	Rename,
	Status::MigrationStatus,
	Validation,
};
use crate::Ontology::Classification::{TypeCategory, TypeFamily};
