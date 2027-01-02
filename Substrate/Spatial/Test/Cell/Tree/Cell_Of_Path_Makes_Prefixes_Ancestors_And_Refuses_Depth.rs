//! # Spatial::Test::Cell::Cell_Of_Path_Makes_Prefixes_Ancestors_And_Refuses_Depth: cell of path makes prefixes ancestors and refuses depth

#[test]
fn Fn() {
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

	assert_eq!(Level(Cell_Of_Path(&["p"; 7]).expect("seven parts fit")), 28);

	let Too_Deep = vec!["p"; 8];

	let Why =
		Cell_Of_Path(&Too_Deep).expect_err("eight parts exceed 30 levels");

	assert!(Why.contains("exceeds the 30 S2 levels"), "{Why}");
}

use Spatial::Cell::{
	Address::{
		Face::Fn as Face,
		Key::Fn as Key,
		Level::Fn as Level,
		Parse_Key::Fn as Parse_Key,
		Token::Fn as Token,
	},
	Embed::{
		Cell_Of_Hash::Fn as Cell_Of_Hash,
		Cell_Of_Path::Fn as Cell_Of_Path,
		Hash::Fn as Hash,
		Key_Of::Fn as Key_Of,
		Key_Of_Path::Fn as Key_Of_Path,
		Part_Levels::Const as Part_Levels,
	},
	Region::{
		Cover::Fn as Cover,
		Path_Cells::Fn as Path_Cells,
		Validate_Path::Fn as Validate_Path,
		Validate_Region::Fn as Validate_Region,
	},
	Tree::{
		Child::Fn as Child,
		Contains::Fn as Contains,
		Parent::Fn as Parent,
		Range::Fn as Range,
		Range_Of::Fn as Range_Of,
	},
};

use crate::Support::Root::Const as Root;
