//! # Spatial::Test::Reflow::Support::Record::New

impl super::Struct {
pub fn New(ID:&str, Path:&str, Region:&str) -> Self {
		Self {
			ID:ID.to_string(),

			Path:Path.to_string(),

			Region:Region.to_string(),

			Seal:Seal_Of(Region),
		}
	}
}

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
use crate::Support::SealOf::Fn as Seal_Of;
