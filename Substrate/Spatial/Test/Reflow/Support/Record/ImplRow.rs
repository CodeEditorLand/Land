//! # Spatial::Test::Reflow::Support::Record::ImplRow: reflow-row access for the support record: id, path, region and seal

impl Row for super::SupportRecordRow {
	fn ID(&self) -> &str { &self.ID }

	fn Path(&self) -> &str { &self.Path }

	fn Region(&self) -> &str { &self.Region }

	fn Set_Region(&mut self, Region: String) { self.Region = Region; }

	fn Reseal(&mut self) { self.Seal = Seal_Of(&self.Region); }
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
