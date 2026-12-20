//! # Spatial::Test::Reflow: cover recomputation, stale detection and batching
//!
//! ## Contract
//!
//! - `Apply` MUST clone a row, recompute its region from its path cover and
//!   reseal it without mutating the input.
//! - `Batch` MUST return reflowed rows and count only changed rows.
//! - `Stale` MUST name rows whose region disagrees with their path cover.
//!
//! ## Limits
//!
//! - One synthetic row type and fixed paths; no store families.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

use Spatial::{
	Cell::{Cover, Key, Path_Cells},
	Reflow::{Apply, Batch, Row, Stale},
};

const Root_Key:&str = "1000000000000000";

const Child_Key:&str = "0c00000000000000";

#[derive(Debug, Clone, PartialEq, Eq)]
struct Record {

	Id:String,

	Path:String,

	Region:String,

	Seal:u32,
}

impl Record {

	fn New(Id:&str, Path:&str, Region:&str) -> Self {
		Self {
			Id:Id.to_string(),

			Path:Path.to_string(),

			Region:Region.to_string(),

			Seal:Seal_Of(Region),
		}
	}
}

fn Seal_Of(Region:&str) -> u32 {

	Region.bytes().fold(2166136261u32, |Hash, Byte| {
		(Hash ^ u32::from(Byte)).wrapping_mul(16777619)
	})
}

impl Row for Record {

	fn Id(&self) -> &str { &self.Id }

	fn Path(&self) -> &str { &self.Path }

	fn Region(&self) -> &str { &self.Region }

	fn Set_Region(&mut self, Region:String) { self.Region = Region; }

	fn Reseal(&mut self) { self.Seal = Seal_Of(&self.Region); }
}

#[test]
fn Apply_Recomputes_The_Cover_And_Reseals_Without_Mutating_Input() {

	let Input = Record::New("row", &format!("{Root_Key}>{Child_Key}"), "");

	let Output = Apply(&Input);

	assert_eq!(Output.Id, "row");

	assert_eq!(Output.Path, Input.Path);

	assert_eq!(Output.Region, format!("{Child_Key},{Root_Key}"));

	assert_eq!(Output.Region, Cover(&Path_Cells(&Input.Path)));

	assert_eq!(Output.Seal, Seal_Of(&Output.Region));

	assert_ne!(Output.Seal, Input.Seal);

	assert_eq!(Input.Region, "");

	assert_eq!(Input.Seal, Seal_Of(""));

	let Invalid = Record::New("row", &format!("{Root_Key}>zz>{Child_Key}"), "");

	assert_eq!(Apply(&Invalid).Region, format!("{Child_Key},{Root_Key}"));

	let Empty = Record::New("empty", "", "stale");

	let Out = Apply(&Empty);

	assert_eq!(Out.Region, "");

	assert_eq!(Out.Seal, Seal_Of(""));
}

#[test]
fn Batch_Counts_Only_Changed_Rows() {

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

#[test]
fn Stale_Names_Rows_Whose_Region_Disagrees_With_Path() {

	let Dirty = Record::New("dirty", &format!("{Root_Key}>{Child_Key}"), "");

	let Wrong = Record::New("wrong", Root_Key, Child_Key);

	let Clean = Apply(&Dirty);

	let Ids:Vec<String> = Stale(&[Clean.clone(), Dirty.clone(), Wrong.clone()]);

	assert_eq!(Ids, vec![String::from("dirty"), String::from("wrong")]);

	assert!(Stale(&[Clean]).is_empty());

	assert!(Stale::<Record>(&[]).is_empty());

	let Empty_Path = Record::New("empty", "", "nonempty");

	assert_eq!(Stale(&[Empty_Path]), vec![String::from("empty")]);
}

#[test]
fn Key_And_Cover_Helpers_Agree_With_Reflow() {

	let Root = Key(1u64 << 60);

	assert_eq!(Root, Root_Key);

	let Child = Spatial::Cell::Child(1u64 << 60, 1).expect("child");

	assert_eq!(Key(Child), Child_Key);

	assert_eq!(
		Cover(&[Root, Child_Key.to_string()]),

		format!("{Child_Key},{Root_Key}")
	);
}
