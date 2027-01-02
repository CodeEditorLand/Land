//! # Spatial::Test::Reflow::Support::ChildKey: the child cell key used by the reflow tests

pub const Const: &str = "0c00000000000000";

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
	Record::SupportRecordRow as Record,
	RootKey::Const as Root_Key,
	SealOf::Fn as Seal_Of,
};
