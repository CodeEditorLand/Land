//! # Syntactic::Summary::Type::Count: Count

use serde::{Deserialize, Serialize};

impl super::Struct {
	/// How many declarations of one kind the file contains.
	pub fn Count(&self, Kind:&str) -> usize {
		S!(Counted(self.Items, |Each| Each.Kind == Kind))
	}
}
