//! # Store::Test::S2Cell: 16-hex keys, level/face/parent/token arithmetic and the store round-trip
//!
//! ## Contract
//!
//! - `S2Cell::Defaults()` MUST return six level-0 face roots with empty
//!   `Parent`, each valid.
//! - `S2Cell::Child(<Cell>, <Index>)` and `S2Cell::Parse_Key(<Key>)` MUST
//!   compute level, face, parent and token; `S2Cell::Key_Of(<Text>, <Level>)`
//!   MUST deterministically embed text at a level, and `Child` MUST refuse an
//!   index outside 0..3 (mechanism: `Result`/`Option`).
//! - `S2Cell::Contains(<Ancestor>, <Cell>)` and `Range`/`Range_Of` MUST select
//!   the subtree; `Cell_Of_Path(<Parts>)` MUST make each prefix the ancestor
//!   cell and MUST refuse a path exceeding the level limit (mechanism:
//!   `Result`).
//! - `S2Cell::Validate` MUST refuse a wrong level, face, parent, token or stale
//!   digest (mechanism: `Result`).
//! - `S2Cell::Write`/`Read` MUST round-trip the six defaults.
//!
//! ## Limits
//!
//! - Fixed keys and paths are used; exhaustive S2 geometry, Hilbert ordering
//!   and every invalid key shape are not covered.
//! - `Parse_Key` refusal is checked for non-hex and wrong-length text only.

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

use std::path::Path;

use Store::S2Cell;

mod Support;

use Support::Scratch;

#[test]
fn The_Six_Face_Roots_Validate() {
	let Row = S2Cell::Defaults();

	assert_eq!(Row.len(), 6, "one root per S2 face");

	for Each in &Row {
		assert!(
			S2Cell::Validate(Path::new(""), Each).is_ok(),
			"root `{}` validates",
			Each.Cell
		);

		assert_eq!(Each.Level, 0);

		assert!(Each.Parent.is_empty());
	}
}

#[test]
fn A_Child_Cell_Computes_Its_Level_Parent_And_Token() {
	let Root = (1u64 << 60) | (0u64 << 61);

	let Child = Root - Root + 3 * (Root >> 2);

	let Id = S2Cell::Parse_Key(&S2Cell::Key(Child)).expect("parses");

	assert_eq!(S2Cell::Level(Id), 1);

	assert_eq!(S2Cell::Face(Id), 0);

	assert_eq!(S2Cell::Parent(Id).map(S2Cell::Key), Some(S2Cell::Key(Root)));

	assert_eq!(S2Cell::Token(Id), "c");

	let mut Each = S2Cell::Type {
		Cell:S2Cell::Key(Id),

		Digest:String::new(),

		Face:0,

		Family:String::from("S2Shape"),

		Kind:String::from("Shape"),

		Level:1,

		Parent:S2Cell::Key(Root),

		Ref:String::from("Shape/1"),

		Token:String::from("c"),
	};

	Each.Digest = S2Cell::Digest_For(&Each);

	assert!(S2Cell::Validate(Path::new(""), &Each).is_ok());
}

#[test]
fn Child_And_Key_Of_Embed_Text_At_A_Level() {
	let Root = 1u64 << 60;

	let Child = S2Cell::Child(Root, 1).expect("root has children");

	assert_eq!(S2Cell::Level(Child), 1);

	assert_eq!(S2Cell::Parent(Child), Some(Root));

	assert!(S2Cell::Child(Root, 4).is_err(), "index 4 is not a child");

	let Key = S2Cell::Key_Of("RendererMain", 1);

	assert_eq!(Key.len(), 16);

	assert_eq!(
		Key,
		S2Cell::Key_Of("RendererMain", 1),
		"the embedding is deterministic"
	);

	let Id = S2Cell::Parse_Key(&Key).expect("key parses");

	assert_eq!(S2Cell::Level(Id), 1);

	assert_eq!(S2Cell::Face(Id), 0);

	let Deeper = S2Cell::Key_Of("RendererMain", 4);

	assert_eq!(S2Cell::Level(S2Cell::Parse_Key(&Deeper).unwrap()), 4);

	assert_ne!(Key, Deeper);

	let mut Each = S2Cell::Defaults().remove(0);

	Each.Cell = Key;

	Each.Parent = S2Cell::Key(Root);

	Each.Level = 1;

	Each.Token = S2Cell::Token(Id);

	Each.Digest = S2Cell::Digest_For(&Each);

	assert!(S2Cell::Validate(Path::new(""), &Each).is_ok());
}

#[test]
fn Range_And_Contains_Select_A_Subtree() {
	let Root = 1u64 << 60;

	let Child = S2Cell::Child(Root, 2).expect("root has children");

	let Grandchild = S2Cell::Child(Child, 1).expect("child has children");

	assert!(S2Cell::Contains(Root, Child));

	assert!(S2Cell::Contains(Root, Grandchild));

	assert!(S2Cell::Contains(Child, Grandchild));

	assert!(!S2Cell::Contains(Child, Root));

	assert!(!S2Cell::Contains(Child, S2Cell::Child(Root, 1).unwrap()));

	let (Min, Max) = S2Cell::Range(Child);

	let Child_Key = S2Cell::Key(Child);

	let Grandchild_Key = S2Cell::Key(Grandchild);

	assert!(
		Min.as_str() <= Child_Key.as_str()
			&& Child_Key.as_str() <= Max.as_str()
	);

	assert!(
		Min.as_str() <= Grandchild_Key.as_str()
			&& Grandchild_Key.as_str() <= Max.as_str(),
		"a descendant is inside the range"
	);

	let (Root_Min, Root_Max) = S2Cell::Range(Root);

	assert_eq!(Root_Min, "1000000000000000");

	assert_eq!(Root_Max, "1fffffffffffffff");

	let (Text_Min, Text_Max) = S2Cell::Range_Of("RendererMain", 1);

	assert!(Text_Min <= Text_Max);

	assert!(Text_Min <= S2Cell::Key_Of("RendererMain", 1));
}

#[test]
fn Cell_Of_Path_Makes_A_Prefix_The_Ancestor_Cell() {
	let Module =
		S2Cell::Cell_Of_Path(&["src/statusbar.ts"]).expect("one part fits");

	let Declaration = S2Cell::Cell_Of_Path(&["src/statusbar.ts", "IStatusbar"])
		.expect("two parts fit");

	assert!(S2Cell::Contains(Module, Declaration));

	assert_eq!(S2Cell::Level(Module), S2Cell::Part_Levels);

	assert_eq!(S2Cell::Level(Declaration), S2Cell::Part_Levels * 2);

	assert_eq!(
		S2Cell::Key_Of_Path(&["src/statusbar.ts", "IStatusbar"]).unwrap(),
		S2Cell::Key(Declaration)
	);

	let Too_Deep = vec!["p"; 8];

	assert!(
		S2Cell::Cell_Of_Path(&Too_Deep).is_err(),
		"8 parts * 4 levels exceeds 30"
	);
}

#[test]
fn A_Key_That_Is_Not_16_Hex_Is_Refused() {
	assert!(S2Cell::Parse_Key("xyz").is_err());

	assert!(S2Cell::Parse_Key("000000000000000").is_err());
}

#[test]
fn A_Wrong_Level_Face_Parent_Token_Or_Digest_Is_Refused() {
	let mut Each = S2Cell::Defaults().remove(0);

	Each.Level = 3;

	assert!(S2Cell::Validate(Path::new(""), &Each).is_err());

	let mut Each = S2Cell::Defaults().remove(0);

	Each.Face = 4;

	assert!(S2Cell::Validate(Path::new(""), &Each).is_err());

	let mut Each = S2Cell::Defaults().remove(0);

	Each.Parent = String::from("1000000000000000");

	assert!(S2Cell::Validate(Path::new(""), &Each).is_err());

	let mut Each = S2Cell::Defaults().remove(0);

	Each.Token = String::from("wrong");

	assert!(S2Cell::Validate(Path::new(""), &Each).is_err());

	let mut Each = S2Cell::Defaults().remove(0);

	Each.Digest = String::from("0000");

	assert!(S2Cell::Validate(Path::new(""), &Each).is_err());
}

#[test]
fn Cells_Round_Trip_Through_The_Store() {
	let At = Scratch("s2-cell");

	S2Cell::Write(&At, &S2Cell::Defaults()).expect("writes cells");

	let Back = S2Cell::Read(&At).expect("reads cells");

	assert_eq!(Back.len(), 6);

	assert_eq!(Back[0].Level, 0);

	let _ = std::fs::remove_file(&At);
}
