//! # Spatial::Test::Reflow::Support::Record::New: create a support reflow record with a seal derived from its region

impl super::SupportRecordRow {
	pub fn New(ID: &str, Path: &str, Region: &str) -> Self {
		Self {
			ID: ID.to_string(),

			Path: Path.to_string(),

			Region: Region.to_string(),

			Seal: Seal_Of(Region),
		}
	}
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
	RootKey::Const as Root_Key,
	SealOf::Fn as Seal_Of,
};
