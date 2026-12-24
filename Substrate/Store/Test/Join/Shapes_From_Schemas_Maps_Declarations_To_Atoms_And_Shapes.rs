//! # LibraryStore::Test::Join::Shapes_From_Schemas_Maps_Declarations_To_Atoms_And_Shapes: Shapes From Schemas Maps Declarations To Atoms And Shapes
//!
//! ## Contract
//!
//! - `Fn` pins the `Shapes_From_Schemas_Maps_Declarations_To_Atoms_And_Shapes` case as authored.

use std::path::Path;
use LibraryStore::Contract::Command;
use LibraryStore::Contract::Proxy;
use LibraryStore::Contract::Route;
use LibraryStore::Contract::Schema;
use LibraryStore::Contract::Service;

#[test]
fn Fn() {
	let Interface = Schema::Type {
		Derivation:String::from("oxc:schema"),

		Extends:Vec::new(),

		Holes:Vec::new(),

		ID:String::from("src/statusbar.ts#IStatusbar"),

		Kind:String::from("interface"),

		Line:Some(1),

		Members:vec![Schema::Member {
			Name:String::from("setEntry"),

			Kind:String::from("method"),

			Signature:String::from("setEntry(e: Entry): void"),
		}],

		Module:String::from("src/statusbar.ts"),

		Name:String::from("IStatusbar"),

		Side:String::from("browser"),

		SourceSha256:Some(String::from("abc")),
	};

	let Enum = Schema::Type {
		Derivation:String::from("oxc:schema"),

		Extends:Vec::new(),

		Holes:Vec::new(),

		ID:String::from("src/statusbar.ts#EntryKind"),

		Kind:String::from("enum"),

		Line:Some(9),

		Members:Vec::new(),

		Module:String::from("src/statusbar.ts"),

		Name:String::from("EntryKind"),

		Side:String::from("browser"),

		SourceSha256:None,
	};

	let Rows = LibraryStore::Inventory::Join::Shapes_From_Schemas::Fn(&[Interface, Enum]);

	assert_eq!(Rows.len(), 2);

	let Shape = Rows.iter().find(|Each| Each.Name == "IStatusbar").unwrap();

	assert_eq!(Shape.ID, "S2Shape/IStatusbar");

	assert_eq!(Shape.Kind, "Shape");

	assert_eq!(Shape.Arity, 1);

	assert!(LibraryStore::Inventory::S2::Family::Shape::Validate(Path::new(""), Shape).is_ok());

	let Atom = Rows.iter().find(|Each| Each.Name == "EntryKind").unwrap();

	assert_eq!(Atom.Kind, "Atom");

	assert_eq!(Atom.Arity, 0);
}
