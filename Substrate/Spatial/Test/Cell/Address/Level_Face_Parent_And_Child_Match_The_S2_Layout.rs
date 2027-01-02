//! # Spatial::Test::Cell::Level_Face_Parent_And_Child_Match_The_S2_Layout: level, face, parent and child match the S2 layout

#[test]
fn Fn() {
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
