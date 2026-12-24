//! # LibraryStore::Flow::Rail::Touch::Key

use super::*;

impl Touch {
	pub fn Key(&self) -> String { format!("{}#{}", self.Rail, self.Seq) }
}
