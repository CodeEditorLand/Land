//! # LibraryStore::Inventory::S2::Address::Reflow::ImplRow_Flow: the reflow row adapter for Flow

impl Spatial::Reflow::Row::ReflowRowTrait for S2::Family::Flow::Type {
	fn ID(&self) -> &str { &self.ID }

	fn Path(&self) -> &str { &self.Path }

	fn Region(&self) -> &str { &self.Region }

	fn Set_Region(&mut self, Region: String) { self.Region = Region; }

	fn Reseal(&mut self) {
		self.Digest = S2::Family::Flow::Digest_For::Fn(self);
	}
}

use super::*;
