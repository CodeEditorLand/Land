//! # Hosted::Object::Dom: DOM handle validation and orphan audit
//!
//! ## Contract
//!
//! - `Handle_Is_Valid(Handle)`: a DOM handle is non-empty text made of ASCII
//!   letters, digits, `.`, `-`, `_` or `:`; whitespace, quotes, brackets and
//!   control characters are refused.
//! - `Audit`: the result of comparing observed DOM handles with the registered
//!   associations: `Orphans` (observed handles with no registered owner),
//!   `Missing` (registered handles not observed) and `Duplicates` (observed
//!   handles seen more than once). Every list is sorted and unique.
//! - `Is_Clean()` reports whether all three lists are empty.
//!
//! ## Limits
//!
//! - The ledger cannot read the DOM; the caller supplies the observed handles.

/// Result of one DOM-handle audit.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Audit {

	/// Observed DOM handles with no registered owner.
	pub Orphans:Vec<String>,

	/// Registered DOM handles not present in the observed set.
	pub Missing:Vec<String>,

	/// Observed DOM handles seen more than once.
	pub Duplicates:Vec<String>,
}

impl Audit {

	/// Reports whether there are no orphans, missing handles or duplicates.
	pub fn Is_Clean(&self) -> bool {
		self.Orphans.is_empty()

			&& self.Missing.is_empty()

			&& self.Duplicates.is_empty()
	}

	/// Total number of orphan DOM handles.
	pub fn Orphan_Count(&self) -> usize { self.Orphans.len() }
}

/// Whether a DOM handle is non-empty printable handle text.
pub fn Handle_Is_Valid(Handle:&str) -> bool {

	!Handle.is_empty()

		&& Handle.chars().all(|Character| {
			Character.is_ascii_alphanumeric()

				|| Character == '.'
				|| Character == '-'
				|| Character == '_'
				|| Character == ':'
		})
}
