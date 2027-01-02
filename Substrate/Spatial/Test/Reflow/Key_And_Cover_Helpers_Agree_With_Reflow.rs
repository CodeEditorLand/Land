//! # Spatial::Test::Reflow::Key_And_Cover_Helpers_Agree_With_Reflow: key and cover helpers agree with reflow

#[test]
fn Fn() {
	let Root = Key(1u64 << 60);

	assert_eq!(Root, Root_Key);

	assert_eq!(
		Key(Spatial::Cell::Tree::Child::Fn(1u64 << 60, 1).expect("child")),
		Child_Key
	);

	assert_eq!(
		Cover(&[Root, Child_Key.to_string()]),
		format!("{Child_Key},{Root_Key}")
	);
}

use Spatial::{
	Cell::{
		Address::Key::Fn as Key,
		Region::{Cover::Fn as Cover, Path_Cells::Fn as Path_Cells},
	},
	Reflow::{
		Apply::Fn as Apply,
		Batch::Fn as Batch,
		Row::ReflowRowTrait as Row,
		Stale::Fn as Stale,
	},
};

use crate::Support::{
	ChildKey::Const as Child_Key,
	Record::SupportRecordRow as Record,
	RootKey::Const as Root_Key,
	SealOf::Fn as Seal_Of,
};
