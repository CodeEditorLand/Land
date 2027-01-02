//! # Spatial::Test::Cell::Cover_Sorts_Dedups_And_Filters_Valid_Keys: cover sorts dedups and filters valid keys

#[test]
fn Fn() {
	let Root_Key = Key(Root);

	let Child_Key = Key(Child(Root, 1).expect("child"));

	assert_eq!(
		Cover(&[
			Root_Key.clone(),
			Child_Key.clone(),
			Root_Key.clone(),
			String::from("zz"),
			String::new(),
		]),
		format!("{Child_Key},{Root_Key}")
	);

	assert_eq!(Cover(&[]), "");

	assert_eq!(Cover(&[String::from("bad")]), "");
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
