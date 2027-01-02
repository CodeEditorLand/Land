//! # Spatial::Test::Reflow::Stale_Names_Rows_Whose_Region_Disagrees_With_Path: stale names rows whose region disagrees with path

#[test]
fn Fn() {
	let Dirty = Record::New("dirty", &format!("{Root_Key}>{Child_Key}"), "");

	let Wrong = Record::New("wrong", Root_Key, Child_Key);

	let Clean = Apply(&Dirty);

	let IDs: Vec<String> =
		Stale(&[Clean.clone(), Dirty.clone(), Wrong.clone()]);

	assert_eq!(IDs, vec![String::from("dirty"), String::from("wrong")]);

	assert!(Stale(&[Clean]).is_empty());

	assert!(Stale::<Record>(&[]).is_empty());

	assert_eq!(
		Stale(&[Record::New("empty", "", "nonempty")]),
		vec![String::from("empty")]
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
