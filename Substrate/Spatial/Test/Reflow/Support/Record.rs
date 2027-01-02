//! # Spatial::Test::Reflow::Support::Record: a test row implementing the reflow row trait

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SupportRecordRow {
	pub ID: String,

	pub Path: String,

	pub Region: String,

	pub Seal: u32,
}

#[path = "Record/ImplRow.rs"]
pub mod ImplRow;

#[path = "Record/New.rs"]
pub mod New;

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
