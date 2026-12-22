//! # Hosted::Dictionary::Checked: validated `surfaces` extraction
//!
//! ## Contract
//!
//! - `Fn(&Value) -> Result<BBTreeSet<String>, String>`: the string `surfaces`
//!   entries of a parsed dictionary, deduplicated, skipping empty names.
//! - Refuses a missing `surfaces` array with ``missing `surfaces` array`` and a
//!   non-string entry with `` `surfaces` entry is not a string`` (mechanism:
//!   `ok_or_else`).
//!
//! ## Limits
//!
//! - Refuses the first non-string entry; later entries are not inspected.
//! - Does not report the offending index.

use bbtree::unsync::BBTreeSet;

use serde_json::Value;

/// Validated `surfaces` extraction: a missing `surfaces` array or a non-string
/// entry refuses with the canonical message.
pub fn Fn(Value:&Value) -> Result<BBTreeSet<String>, String> {

	let Items = Value
		.get("surfaces")
		.and_then(|Item| Item.as_array())
		.ok_or_else(|| "missing `surfaces` array".to_string())?;

	let mut Out:BBTreeSet<String> = BBTreeSet::new();

	for Item in Items.iter() {
		let Name = Item
			.as_str()
			.ok_or_else(|| "`surfaces` entry is not a string".to_string())?;

		if !Name.is_empty() {
			Out.insert(Name.to_string());
		}
	}

	Ok(Out)
}
