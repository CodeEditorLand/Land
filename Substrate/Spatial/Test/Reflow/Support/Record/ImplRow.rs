//! # Spatial::Test::Reflow::Support::Record::ImplRow

impl Row for super::Struct {
	fn ID(&self) -> &str { &self.ID }

	fn Path(&self) -> &str { &self.Path }

	fn Region(&self) -> &str { &self.Region }

	fn Set_Region(&mut self, Region:String) { self.Region = Region; }

	fn Reseal(&mut self) { self.Seal = Seal_Of(&self.Region); }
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
