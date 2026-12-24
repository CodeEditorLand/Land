//! # Spatial::Test::Reflow::Batch_Counts_Only_Changed_Rows

use Spatial::{
	Cell::{
		Address::Key::Fn as Key,
		Region::Cover::Fn as Cover,
		Region::Path_Cells::Fn as Path_Cells,
	},
	Reflow::{
		Apply::Fn as Apply,
		Batch::Fn as Batch,
		Row::Trait as Row,
		Stale::Fn as Stale,
	},
};

use crate::Support::RootKey::Const as Root_Key;
use crate::Support::ChildKey::Const as Child_Key;
use crate::Support::Record::Struct as Record;
use crate::Support::SealOf::Fn as Seal_Of;

#[test]
fn Fn() {
	let Dirty = Record::New("dirty", &format!("{Root_Key}>{Child_Key}"), "");

	let Clean = Apply(&Dirty);

	assert_eq!(Clean.Region, format!("{Child_Key},{Root_Key}"));

	let (Output, Changed) = Batch(&[Clean.clone(), Dirty.clone()]);

	assert_eq!(Changed, 1);

	assert_eq!(Output.len(), 2);

	assert_eq!(Output[0], Clean);

	assert_eq!(Output[1].Region, Clean.Region);

	assert_eq!(Output[1].Seal, Clean.Seal);

	let (Same, None_Changed) = Batch(&[Clean.clone()]);

	assert_eq!(None_Changed, 0);

	assert_eq!(Same, vec![Clean]);

	let (Empty, Zero) = Batch::<Record>(&[]);

	assert_eq!(Zero, 0);

	assert!(Empty.is_empty());
}
