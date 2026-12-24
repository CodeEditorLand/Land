//! # Spatial::Test::Reflow::Support::Record

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	pub ID:String,

	pub Path:String,

	pub Region:String,

	pub Seal:u32,
}

#[path = "Record/ImplRow.rs"]
pub mod ImplRow;
#[path = "Record/New.rs"]
pub mod New;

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
