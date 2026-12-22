//! # LibraryStore::Test::S2Query: subtree queries over derived shapes and plane invocations
//!
//! ## Contract
//!
//! - `S2::Query::Shapes_In_Path(<Shapes>, <Parts>)` MUST return the shapes
//!   whose module or declaration prefix matches `<Parts>` and an empty list for
//!   an absent path.
//! - `S2::Query::Cells_In_Path(<At>, <Parts>)` MUST range-scan the store for
//!   the cells inside the path's subtree.
//! - `S2::Query::Invocations_In`, `Sequences_In` and `Flows_In` MUST return the
//!   rows whose sequence cell matches the given cell.
//! - Refuses a store read failure through `Result` from `Cells_In_Path` and a
//!   path that cannot be mapped through the shape/cell queries' `Result`.
//!
//! ## Limits
//!
//! - Uses synthetic schemas/surfaces and one scratch store; only the listed
//!   module and declaration paths are covered.
//! - Refusal cases for invalid paths are exercised in `S2Cell`, not here.
//! - Return ordering is asserted only for the small fixtures, not as a general
//!   guarantee.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use LibraryStore::{S2, Schema};

#[path = "../Support.rs"]
mod Support;

use Support::Scratch;

fn Decl(Module:&str, Name:&str) -> Schema::Type {
	Schema::Type {
		Derivation:String::from("test"),

		Extends:Vec::new(),

		Holes:Vec::new(),

		ID:format!("{Module}#{Name}"),

		Kind:String::from("interface"),

		Line:Some(1),

		Members:Vec::new(),

		Module:String::from(Module),

		Name:String::from(Name),

		Side:String::from("browser"),

		SourceSha256:None,
	}
}

#[test]
fn Shapes_In_Path_Selects_A_Module_And_A_Declaration() {
	let Schemas = vec![
		Decl("src/statusbar.ts", "IStatusbar"),
		Decl("src/statusbar.ts", "EntryKind"),
		Decl("src/other.ts", "IOther"),
	];

	let Shapes = LibraryStore::Join::Shapes_From_Schemas(&Schemas);

	let Module = S2::Query::Shapes_In_Path(&Shapes, &["src/statusbar.ts"])
		.expect("the module path fits");

	assert_eq!(
		Module.len(),

		2,

		"both statusbar declarations: {:?}",

		Module.iter().map(|Each| &Each.Name).collect::<Vec<_>>()
	);

	let One =
		S2::Query::Shapes_In_Path(&Shapes, &["src/statusbar.ts", "IStatusbar"])
			.expect("the declaration path fits");

	assert_eq!(One.len(), 1);

	assert_eq!(One[0].Name, "IStatusbar");

	let Other = S2::Query::Shapes_In_Path(&Shapes, &["src/other.ts"]).unwrap();

	assert_eq!(Other.len(), 1);

	assert_eq!(Other[0].Name, "IOther");

	let Missing =
		S2::Query::Shapes_In_Path(&Shapes, &["src/absent.ts"]).unwrap();

	assert!(Missing.is_empty());
}

#[test]
fn Cells_In_Path_Reads_A_Subtree_By_Range_Scan() {

	let Row = |ID:u64| {
		let mut Each = LibraryStore::S2::Cell::Type {
			Cell:Spatial::Cell::Key(ID),

			Digest:String::new(),

			Face:Spatial::Cell::Face(ID),

			Family:String::from("S2Shape"),

			Kind:String::from("Shape"),

			Level:Spatial::Cell::Level(ID),

			Parent:Spatial::Cell::Parent(ID)
				.map(Spatial::Cell::Key)
				.unwrap_or_default(),

			Ref:String::from("test"),

			Token:Spatial::Cell::Token(ID),
		};

		Each.Digest = LibraryStore::S2::Cell::Digest_For(&Each);

		Each
	};

	let Module = Spatial::Cell::Cell_Of_Path(&["src/statusbar.ts"]).unwrap();

	let Declaration =
		Spatial::Cell::Cell_Of_Path(&["src/statusbar.ts", "IStatusbar"])
			.unwrap();

	let Other = Spatial::Cell::Cell_Of_Path(&["src/other.ts"]).unwrap();

	let At = Scratch("s2-query");

	LibraryStore::S2::Cell::Write(&At, &[Row(Module), Row(Declaration), Row(Other)])
		.unwrap();

	let Inside = S2::Query::Cells_In_Path(&At, &["src/statusbar.ts"])
		.expect("the range scan reads the subtree");

	assert_eq!(
		Inside.len(),

		2,

		"the module cell and its declaration: {:?}",

		Inside.iter().map(|Each| &Each.Cell).collect::<Vec<_>>()
	);

	assert!(
		Inside.iter().all(|Each| { Each.Cell != Spatial::Cell::Key(Other) })
	);

	let One =
		S2::Query::Cells_In_Path(&At, &["src/statusbar.ts", "IStatusbar"])
			.unwrap();

	assert_eq!(One.len(), 1);

	assert_eq!(One[0].Cell, Spatial::Cell::Key(Declaration));

	let _ = std::fs::remove_file(&At);
}

#[test]
fn Invocations_In_Follows_Their_Sequence_Cell() {

	let Row = |Plane:&str, Mechanism:&str, Key:&str| {
		let Plane = String::from(Plane);

		let Mechanism = String::from(Mechanism);

		let Key = String::from(Key);

		LibraryStore::Surface::Type {
			Derivation:String::from("test"),

			ID:LibraryStore::Surface::Id_Of(&Plane, &Mechanism, &Key, ""),

			Key,

			Mechanism,

			Method:String::new(),

			Owner:String::new(),

			Plane,

			Provider:String::from("Unknown"),

			Signature:String::new(),

			Source:String::from("fixture.ts:1"),

			Status:String::from("Derived"),
		}
	};

	let S2 = LibraryStore::Join::S2_From_Surfaces(&[
		Row("RendererMain", "ipcRenderer", "vscode:message"),

		Row("RendererMain", "channel-call", "statusbar:set"),

		Row("RendererExtHost", "vscode-api", "workspace.openTextDocument"),
	]);

	let Cell = Spatial::Cell::Cell_Of_Path(&["Plane", "RendererMain"]).unwrap();

	let Main = S2::Query::Invocations_In(&S2.Invocations, &S2.Sequences, Cell);

	assert_eq!(Main.len(), 2);

	assert!(
		Main.iter().all(|Each| Each.Sequence == "S2Sequence/RendererMain"),

		"only the plane's invocations: {:?}",

		Main.iter().map(|Each| &Each.Sequence).collect::<Vec<_>>()
	);

	let Sequences = S2::Query::Sequences_In(&S2.Sequences, Cell);

	assert_eq!(Sequences.len(), 1);

	let Flows = LibraryStore::Join::Flows_From_Sequences(&S2.Sequences);

	assert_eq!(S2::Query::Flows_In(&Flows, Cell).len(), 1);
}
