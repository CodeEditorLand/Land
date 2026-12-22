//! # Hosted::Dictionary::ReadChecked: read and validate `Dictionary.json`
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> Result<BBTreeSet<String>, Error::Enum>`: reads and parses
//!   `Dictionary.json`, then validates its `surfaces` array through
//!   `Checked::Fn`.
//! - Refuses an unreadable, malformed or malformed-shape dictionary with the
//!   matching `Error::Enum` variant (mechanism: `Result`).
//!
//! ## Limits
//!
//! - An empty surface set is returned, not refused; callers decide whether an
//!   empty dictionary is `Dictionary_Missing`.
//! - The shape error carries the `Checked::Fn` message without a path.

use std::path::Path;

use bbtree::unsync::BBTreeSet;

/// Reads `Dictionary.json` and validates its `surfaces` array.
pub fn Fn(Path:&Path) -> Result<BBTreeSet<String>, super::Error::Enum> {
	let Value = super::Value::Fn(Path)?;

	super::Checked::Fn(&Value).map_err(super::Error::Enum::Shape)
}
