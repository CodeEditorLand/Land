//! # Spatial::Test::Reflow::Support::RootKey: the root cell key used by the reflow tests

pub const Const: &str = "1000000000000000";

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
	SealOf::Fn as Seal_Of,
};
