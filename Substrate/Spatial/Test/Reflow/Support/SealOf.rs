//! # Spatial::Test::Reflow::Support::SealOf

pub fn Fn(Region:&str) -> u32 {
	Region.bytes().fold(2166136261u32, |Hash, Byte| {
		(Hash ^ u32::from(Byte)).wrapping_mul(16777619)
	})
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
use crate::Support::Record::Struct as Record;
