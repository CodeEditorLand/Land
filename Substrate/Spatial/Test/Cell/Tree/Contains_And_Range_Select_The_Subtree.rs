//! # Spatial::Test::Cell::Contains_And_Range_Select_The_Subtree: contains and range select the subtree

#[test]
fn Fn() {
	let Child_Cell = Child(Root, 1).expect("root has children");

	let Sibling = Child(Root, 2).expect("root has children");

	let Grandchild = Child(Child_Cell, 2).expect("child has children");

	assert!(Contains(Root, Child_Cell));

	assert!(Contains(Root, Grandchild));

	assert!(Contains(Child_Cell, Grandchild));

	assert!(Contains(Child_Cell, Child_Cell));

	assert!(!Contains(Child_Cell, Root));

	assert!(!Contains(Child_Cell, Sibling));

	assert!(!Contains(Root, ((1u64 << 61) | (1u64 << 60))));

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

	let (Cell_Min, Cell_Max) = Range(Parse_Key(&Text_Key).expect("key parses"));

	assert_eq!((Text_Min, Text_Max), (Cell_Min, Cell_Max));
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
