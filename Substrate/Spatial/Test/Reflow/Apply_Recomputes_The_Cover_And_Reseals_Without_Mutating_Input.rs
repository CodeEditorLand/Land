//! # Spatial::Test::Reflow::Apply_Recomputes_The_Cover_And_Reseals_Without_Mutating_Input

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
	let Input = Record::New("row", &format!("{Root_Key}>{Child_Key}"), "");

	let Output = Apply(&Input);

	assert_eq!(Output.ID, "row");

	assert_eq!(Output.Path, Input.Path);

	assert_eq!(Output.Region, format!("{Child_Key},{Root_Key}"));

	assert_eq!(Output.Region, Cover(&Path_Cells(&Input.Path)));

	assert_eq!(Output.Seal, Seal_Of(&Output.Region));

	assert_ne!(Output.Seal, Input.Seal);

	assert_eq!(Input.Region, "");

	assert_eq!(Input.Seal, Seal_Of(""));

	assert_eq!(
		Apply(&Record::New("row", &format!("{Root_Key}>zz>{Child_Key}"), ""))
			.Region,
		format!("{Child_Key},{Root_Key}")
	);

	let Empty = Record::New("empty", "", "stale");

	let Out = Apply(&Empty);

	assert_eq!(Out.Region, "");

	assert_eq!(Out.Seal, Seal_Of(""));
}
