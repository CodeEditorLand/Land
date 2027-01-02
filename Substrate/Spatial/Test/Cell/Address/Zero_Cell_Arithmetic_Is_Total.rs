//! # Spatial::Test::Cell::Zero_Cell_Arithmetic_Is_Total: zero cell arithmetic is total

#[test]
fn Fn() {
	assert!(!Contains(0, Root));

	assert!(!Contains(Root, 0));

	assert!(!Contains(0, 0));

	assert_eq!(
		Range(0),
		(String::from("0000000000000000"), String::from("0000000000000000"))
	);

	assert_eq!(Key(0), "0000000000000000");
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
