//! # Spatial::Test::Cell: S2 key, hierarchy, range, path and cover algebra
//!
//! ## Contract
//!
//! - `Key`/`Parse_Key` MUST round-trip canonical 16-hex keys and refuse bad
//!   lengths/non-hex text.
//! - `Level`/`Face`/`Parent`/`Child`/`Contains`/`Range` MUST implement the u64
//!   S2 layout, including refusal at level 30 and invalid zero ids.
//! - `Hash`/`Cell_Of_Hash`/`Key_Of`/`Cell_Of_Path`/`Key_Of_Path` MUST be
//!   deterministic and make each path prefix an ancestor.
//! - `Token`/`Cover`/`Path_Cells`/`Validate_Path`/`Validate_Region` MUST
//!   normalise, split and validate keys.
//!
//! ## Limits
//!
//! - Fixed keys and paths only; no exhaustive S2 geometry or Hilbert ordering.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

use Spatial::Cell::{
	Cell_Of_Hash,
	Cell_Of_Path,
	Child,
	Contains,
	Cover,
	Face,
	Hash,
	Key,
	Key_Of,
	Key_Of_Path,
	Level,
	Parent,
	Parse_Key,
	Part_Levels,
	Path_Cells,
	Range,
	Range_Of,
	Token,
	Validate_Path,
	Validate_Region,
};

const Root:u64 = 1u64 << 60;

#[test]
fn Key_And_Parse_Key_Round_Trip_And_Refuse_Bad_Text() {

	let Child = Child(Root, 1).expect("root has children");

	assert_eq!(Key(Child), "0c00000000000000");

	assert_eq!(Parse_Key("0c00000000000000"), Ok(Child));

	assert_eq!(Parse_Key(&Key(Root)), Ok(Root));

	assert!(Parse_Key("xyz").is_err());

	assert!(Parse_Key("000000000000000").is_err());

	assert!(Parse_Key("00000000000000000").is_err());

	assert!(Parse_Key("000000000000000g").is_err());

	assert!(Parse_Key("").is_err());
}

#[test]
fn Level_Face_Parent_And_Child_Match_The_S2_Layout() {

	assert_eq!(Level(Root), 0);

	assert_eq!(Face(Root), 0);

	assert_eq!(Parent(Root), None);

	let Face_One = (1u64 << 61) | (1u64 << 60);

	assert_eq!(Face(Face_One), 1);

	assert_eq!(Level(Face_One), 0);

	assert_eq!(Parent(Face_One), None);

	let Child_Cell = Child(Root, 1).expect("root has children");

	assert_eq!(Child_Cell, 0x0C00_0000_0000_0000);

	assert_eq!(Level(Child_Cell), 1);

	assert_eq!(Face(Child_Cell), 0);

	assert_eq!(Parent(Child_Cell), Some(Root));

	let Grandchild = Child(Child_Cell, 2).expect("child has children");

	assert_eq!(Level(Grandchild), 2);

	assert_eq!(Parent(Grandchild), Some(Child_Cell));

	assert!(Child(Root, 4).is_err());

	let mut At_30 = Root;

	for _ in 0..30 {
		At_30 = Child(At_30, 0).expect("levels 0..30 have children");
	}

	assert_eq!(Level(At_30), 30);

	assert!(Child(At_30, 0).is_err());

	assert!(Child(0, 0).is_err());
}

#[test]
fn Contains_And_Range_Select_The_Subtree() {

	let Child_Cell = Child(Root, 1).expect("root has children");

	let Sibling = Child(Root, 2).expect("root has children");

	let Grandchild = Child(Child_Cell, 2).expect("child has children");

	assert!(Contains(Root, Child_Cell));

	assert!(Contains(Root, Grandchild));

	assert!(Contains(Child_Cell, Grandchild));

	assert!(Contains(Child_Cell, Child_Cell));

	assert!(!Contains(Child_Cell, Root));

	assert!(!Contains(Child_Cell, Sibling));

	let Face_One = (1u64 << 61) | (1u64 << 60);

	assert!(!Contains(Root, Face_One));

	let (Root_Min, Root_Max) = Range(Root);

	assert_eq!(Root_Min, "0000000000000001");

	assert_eq!(Root_Max, "1fffffffffffffff");

	let (Min, Max) = Range(Child_Cell);

	assert_eq!(Min, "0800000000000001");

	assert_eq!(Max, "0fffffffffffffff");

	assert!(Min.as_str() <= Key(Child_Cell).as_str());

	assert!(Key(Child_Cell).as_str() <= Max.as_str());

	assert!(Min.as_str() <= Key(Grandchild).as_str());

	assert!(Key(Grandchild).as_str() <= Max.as_str());

	assert!(
		!(Min.as_str() <= Key(Sibling).as_str()
			&& Key(Sibling).as_str() <= Max.as_str())
	);

	let (Text_Min, Text_Max) = Range_Of("RendererMain", 1);

	let Text_Key = Key_Of("RendererMain", 1);

	assert!(Text_Min <= Text_Max);

	assert!(Text_Min <= Text_Key && Text_Key <= Text_Max);

	let Parsed = Parse_Key(&Text_Key).expect("key parses");

	let (Cell_Min, Cell_Max) = Range(Parsed);

	assert_eq!((Text_Min, Text_Max), (Cell_Min, Cell_Max));
}

#[test]
fn Hash_And_Cell_Of_Hash_Are_Deterministic() {

	assert_eq!(Hash(""), 0xCBF29CE484222325);

	assert_eq!(Hash("a"), 0xAF63DC4C8601EC8C);

	assert_eq!(Cell_Of_Hash(Hash("RendererMain"), 0), Root);

	assert_eq!(
		Cell_Of_Hash(Hash("RendererMain"), 1),

		Parse_Key(&Key_Of("RendererMain", 1)).expect("key parses")
	);

	assert_eq!(Key_Of("RendererMain", 1).len(), 16);

	assert_eq!(Key_Of("RendererMain", 1), Key_Of("RendererMain", 1));

	assert_eq!(
		Cell_Of_Hash(Hash("RendererMain"), 99),

		Cell_Of_Hash(Hash("RendererMain"), 30)
	);

	assert_ne!(Key_Of("RendererMain", 1), Key_Of("RendererExtHost", 1));
}

#[test]
fn Cell_Of_Path_Makes_Prefixes_Ancestors_And_Refuses_Depth() {

	assert_eq!(Cell_Of_Path(&[]), Ok(Root));

	let Module = Cell_Of_Path(&["src/statusbar.ts"]).expect("one part fits");

	let Declaration = Cell_Of_Path(&["src/statusbar.ts", "IStatusbar"])
		.expect("two parts fit");

	assert!(Contains(Module, Declaration));

	assert_eq!(Level(Module), Part_Levels);

	assert_eq!(Level(Declaration), Part_Levels * 2);

	assert_eq!(
		Key_Of_Path(&["src/statusbar.ts", "IStatusbar"]).expect("path key"),

		Key(Declaration)
	);

	let Seven = Cell_Of_Path(&["p"; 7]).expect("seven parts fit");

	assert_eq!(Level(Seven), 28);

	let Too_Deep = vec!["p"; 8];

	let Why =
		Cell_Of_Path(&Too_Deep).expect_err("eight parts exceed 30 levels");

	assert!(Why.contains("exceeds the 30 S2 levels"), "{Why}");
}

#[test]
fn Token_Trims_Trailing_Zeros() {

	assert_eq!(Token(Root), "1");

	assert_eq!(Token(Child(Root, 1).expect("child")), "0c");

	assert_eq!(Token(1), "0000000000000001");

	assert_eq!(Token(0), "");
}

#[test]
fn Cover_Sorts_Dedups_And_Filters_Valid_Keys() {

	let Root_Key = Key(Root);

	let Child_Key = Key(Child(Root, 1).expect("child"));

	let Joined = Cover(&[
		Root_Key.clone(),

		Child_Key.clone(),

		Root_Key.clone(),

		String::from("zz"),

		String::new(),
	]);

	assert_eq!(Joined, format!("{Child_Key},{Root_Key}"));

	assert_eq!(Cover(&[]), "");

	assert_eq!(Cover(&[String::from("bad")]), "");
}

#[test]
fn Path_Cells_And_Validate_Helpers_Split_And_Refuse() {

	let Root_Key = Key(Root);

	let Child_Key = Key(Child(Root, 1).expect("child"));

	assert_eq!(Path_Cells("a>b>>c"), vec!["a", "b", "c"]);

	assert_eq!(Path_Cells(""), Vec::<String>::new());

	assert_eq!(Path_Cells(">"), Vec::<String>::new());

	assert!(Validate_Path("").is_ok());

	assert!(Validate_Path(&format!("{Root_Key}>{Child_Key}")).is_ok());

	assert!(Validate_Path(&format!("{Root_Key}>>{Child_Key}")).is_ok());

	let Why = Validate_Path(&format!("{Root_Key}>bad>{Child_Key}"))
		.expect_err("bad segment refused");

	assert!(Why.contains("bad"), "{Why}");

	assert!(Validate_Region("").is_ok());

	assert!(Validate_Region(&format!("{Root_Key},{Child_Key}")).is_ok());

	assert!(Validate_Region(&format!("{Root_Key},,{Child_Key}")).is_ok());

	let Why = Validate_Region(&format!("{Root_Key},bad,alsoBad"))
		.expect_err("first bad key refused");

	assert!(Why.contains("bad"), "{Why}");

	assert!(!Why.contains("alsoBad"), "{Why}");
}

#[test]
fn Zero_Cell_Arithmetic_Is_Total() {

	assert!(!Contains(0, Root));

	assert!(!Contains(Root, 0));

	assert!(!Contains(0, 0));

	assert_eq!(
		Range(0),

		(String::from("0000000000000000"), String::from("0000000000000000"))
	);

	assert_eq!(Key(0), "0000000000000000");
}
