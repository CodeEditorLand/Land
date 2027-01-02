//! # LibraryStore::Flow::Rail::Touch::Key: the touch key `Rail#Seq`

impl Touch {
	pub fn Key(&self) -> String { format!("{}#{}", self.Rail, self.Seq) }
}

use super::*;
