//! # Spatial::Test::Reflow::Support::ChildKey

pub const Const:&str = "0c00000000000000";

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
use crate::Support::Record::Struct as Record;
use crate::Support::SealOf::Fn as Seal_Of;
