//! # LibraryStore::Build::Manifest::Report::Clean: clean

impl Report {
	pub fn Clean(&self) -> bool {
		self.Forbidden_Hits.is_empty()
			&& self.Missing_Included.is_empty()
			&& self.Missing_Tokens.is_empty()
	}
}

use super::*;
