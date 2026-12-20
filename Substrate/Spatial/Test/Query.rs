//! # Spatial::Test::Query: subtree, linked, lookup and range queries
//!
//! ## Contract
//!
//! - `In`/`In_Path` MUST keep rows whose deepest path cell parses and lies
//!   inside the query cell, including `>`-joined paths, and exclude bad paths.
//! - `Linked_In` MUST follow target rows the same way.
//! - `Lookup` MUST return the first matching key's value.
//! - `Cells_In`/`Cells_In_Path` MUST derive the range and call the reader once.
//!
//! ## Limits
//!
//! - Synthetic rows and one range closure; no store files.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

use Spatial::{
	Cell::{Cell_Of_Path, Key, Range},
	Query::{Cells_In, Cells_In_Path, In, In_Path, Linked_In, Lookup},
};

#[derive(Debug)]
struct Path_Item {

	Id:String,

	Path:String,
}

impl Spatial::Query::Path_Row for Path_Item {

	fn Id(&self) -> &str { &self.Id }

	fn Path(&self) -> &str { &self.Path }
}

#[derive(Debug)]
struct Link_Item {

	Target:String,
}

impl Spatial::Query::Link_Row for Link_Item {

	fn Target(&self) -> &str { &self.Target }
}

#[derive(Debug)]
struct Keyed_Item {

	Key:String,

	Value:String,
}

impl Spatial::Query::Keyed_Row for Keyed_Item {

	fn Key(&self) -> &str { &self.Key }

	fn Value(&self) -> &str { &self.Value }
}

fn Row(Id:&str, Path:&str) -> Path_Item {

	Path_Item { Id:Id.to_string(), Path:Path.to_string() }
}

fn Link(Target:&str) -> Link_Item { Link_Item { Target:Target.to_string() } }

fn Keyed(Key:&str, Value:&str) -> Keyed_Item {

	Keyed_Item { Key:Key.to_string(), Value:Value.to_string() }
}

fn Ids<'a>(Rows:&[&'a Path_Item]) -> Vec<&'a str> {

	Rows.iter().map(|Each| Each.Id.as_str()).collect()
}

#[test]
fn In_Selects_Subtree_Rows_And_Skips_Bad_Paths() {

	let Module = Cell_Of_Path(&["src/statusbar.ts"]).expect("module cell");

	let Declaration = Cell_Of_Path(&["src/statusbar.ts", "IStatusbar"])
		.expect("declaration cell");

	let Other = Cell_Of_Path(&["src/other.ts"]).expect("other cell");

	let Module_Key = Key(Module);

	let Declaration_Key = Key(Declaration);

	let Other_Key = Key(Other);

	let Rows = vec![
		Row("module", &Module_Key),

		Row("declaration", &Declaration_Key),

		Row("deep", &format!("{Module_Key}>{Declaration_Key}")),

		Row("other", &Other_Key),

		Row("bad", "zz"),

		Row("mixed", &format!("{Module_Key}>bad")),

		Row("empty", ""),
	];

	assert_eq!(Ids(&In(&Rows, Module)), vec!["module", "declaration", "deep"]);

	assert_eq!(Ids(&In(&Rows, Declaration)), vec!["declaration", "deep"]);

	assert_eq!(Ids(&In(&Rows, Other)), vec!["other"]);

	let Empty = In::<Path_Item>(&[], Module);

	assert!(Empty.is_empty());
}

#[test]
fn In_Path_Derives_The_Query_Cell_And_Refuses_Deep_Paths() {

	let Module = Cell_Of_Path(&["src/statusbar.ts"]).expect("module cell");

	let Declaration = Cell_Of_Path(&["src/statusbar.ts", "IStatusbar"])
		.expect("declaration cell");

	let Rows = vec![
		Row("module", &Key(Module)),

		Row("declaration", &Key(Declaration)),

		Row("deep", &format!("{}>{}", Key(Module), Key(Declaration))),
	];

	let Module_Rows = In_Path(&Rows, &["src/statusbar.ts"]).expect("path maps");

	assert_eq!(Ids(&Module_Rows), vec!["module", "declaration", "deep"]);

	let Decl_Rows =
		In_Path(&Rows, &["src/statusbar.ts", "IStatusbar"]).expect("path maps");

	assert_eq!(Ids(&Decl_Rows), vec!["declaration", "deep"]);

	let Too_Deep = vec!["p"; 8];

	let Why = In_Path(&Rows, &Too_Deep).expect_err("too deep refused");

	assert!(Why.contains("exceeds the 30 S2 levels"), "{Why}");
}

#[test]
fn Linked_In_Follows_Target_Paths() {

	let Module = Cell_Of_Path(&["src/statusbar.ts"]).expect("module cell");

	let Declaration = Cell_Of_Path(&["src/statusbar.ts", "IStatusbar"])
		.expect("declaration cell");

	let Other = Cell_Of_Path(&["src/other.ts"]).expect("other cell");

	let Module_Key = Key(Module);

	let Declaration_Key = Key(Declaration);

	let Targets = vec![
		Row("module", &Module_Key),

		Row("declaration", &Declaration_Key),

		Row("deep", &format!("{Module_Key}>{Declaration_Key}")),

		Row("other", &Key(Other)),

		Row("bad", "zz"),

		Row("empty", ""),
	];

	let Links = vec![
		Link("module"),

		Link("declaration"),

		Link("deep"),

		Link("other"),

		Link("bad"),

		Link("empty"),

		Link("missing"),
	];

	let All = Linked_In(&Links, &Targets, Module);

	assert_eq!(All.len(), 3);

	assert_eq!(
		All.iter().map(|Each| Each.Target.as_str()).collect::<Vec<_>>(),

		vec!["module", "declaration", "deep"]
	);

	let Decl = Linked_In(&Links, &Targets, Declaration);

	assert_eq!(
		Decl.iter().map(|Each| Each.Target.as_str()).collect::<Vec<_>>(),

		vec!["declaration", "deep"]
	);

	let Other_Links = Linked_In(&Links, &Targets, Other);

	assert_eq!(Other_Links.len(), 1);

	assert_eq!(Other_Links[0].Target, "other");
}

#[test]
fn Lookup_Returns_The_First_Matching_Value() {

	let Rows =
		vec![Keyed("a", "first"), Keyed("a", "second"), Keyed("b", "third")];

	assert_eq!(Lookup(&Rows, "a"), Some("first"));

	assert_eq!(Lookup(&Rows, "b"), Some("third"));

	assert_eq!(Lookup(&Rows, "c"), None);

	assert_eq!(Lookup::<Keyed_Item>(&[], "a"), None);
}

#[test]
fn Cells_In_And_Cells_In_Path_Derive_The_Range_Once() {

	let Module = Cell_Of_Path(&["src/statusbar.ts"]).expect("module cell");

	let Declaration = Cell_Of_Path(&["src/statusbar.ts", "IStatusbar"])
		.expect("declaration cell");

	let (Expected_Min, Expected_Max) = Range(Declaration);

	let Rows = Cells_In(
		|Min, Max| {
			assert_eq!(
				(Min, Max),

				(Expected_Min.as_str(), Expected_Max.as_str())
			);

			Ok(vec![1u8, 2, 3])
		},

		Declaration,
	)
	.expect("reader succeeds");

	assert_eq!(Rows, vec![1u8, 2, 3]);

	let Why =
		Cells_In::<Vec<u8>>(|_, _| Err(String::from("read failed")), Module)
			.expect_err("reader error propagates");

	assert_eq!(Why, "read failed");

	let (Expected_Min, Expected_Max) = Range(Declaration);

	let Path_Rows = Cells_In_Path(
		|Min, Max| {
			assert_eq!(
				(Min, Max),

				(Expected_Min.as_str(), Expected_Max.as_str())
			);

			Ok(vec!["row"])
		},

		&["src/statusbar.ts", "IStatusbar"],
	)
	.expect("path reader succeeds");

	assert_eq!(Path_Rows, vec!["row"]);

	let Too_Deep = vec!["p"; 8];

	let Why = Cells_In_Path::<Vec<u8>>(
		|_, _| Err(String::from("reader must not run")),

		&Too_Deep,
	)
	.expect_err("too deep refused before reading");

	assert!(Why.contains("exceeds the 30 S2 levels"), "{Why}");
}
