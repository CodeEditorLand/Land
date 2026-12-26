//! # Composite::Vocabulary::Dialect::Dialect::Has: Dialect::Has

impl Dialect {

	/// Whether this dialect declares `Operation`.
	pub fn Has(&self, Operation:&str) -> bool {
		self.Operations.iter().any(|Each| Each == Operation)
	}
}

use super::Struct as Dialect;

use crate::Vocabulary::Catalogue::Lookup::Has::Fn as Has;
