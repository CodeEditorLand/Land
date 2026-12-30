//! # LibraryStore::Flow::Rail::Touch::Key

impl Touch {

	pub fn Key(&self) -> String { format!("{}#{}", self.Rail, self.Seq) }
}

use super::*;
