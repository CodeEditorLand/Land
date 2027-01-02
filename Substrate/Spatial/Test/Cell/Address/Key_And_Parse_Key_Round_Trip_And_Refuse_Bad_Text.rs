//! # Spatial::Test::Cell::Key_And_Parse_Key_Round_Trip_And_Refuse_Bad_Text: key and parse key round trip and refuse bad text

#[test]
fn Fn() {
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
