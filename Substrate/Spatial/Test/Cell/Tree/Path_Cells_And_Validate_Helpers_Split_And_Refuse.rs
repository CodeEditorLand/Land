//! # Spatial::Test::Cell::Path_Cells_And_Validate_Helpers_Split_And_Refuse: path cells and validate helpers split and refuse

#[test]
fn Fn() {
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
