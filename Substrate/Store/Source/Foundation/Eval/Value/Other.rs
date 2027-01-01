//! # LibraryStore::Foundation::Eval::Value::Other: evaluate an unknown or Element-scoped family key
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Other>, <ID>) -> Result<String, String>`: routes the
//!   Element-scoped filters (`features`, `reducers`, `routes`, `capabilities`,
//!   `requirements`, `all`) to the `Element` leaf, and otherwise prints the
//!   unknown-family message naming the known families.
//!
//! ## Limits
//!
//! - Reads nothing unless the Element leaf runs.

/// Evaluate an unknown or Element-scoped family key.
pub fn Fn(Store: &Path, Other: &str, ID: &str) -> Result<String, String> {
	let mut Out = Hosted::Text::Builder::TextBuilderRow::New();

	if ["features", "reducers", "routes", "capabilities", "requirements", "all"]
		.contains(&ID)
	{
		return super::super::Kind::Element::Fn(Store, Other, ID);
	}

	Out.Text("eval: unknown key family `");

	Out.Text(Other);

	Out.Text(
		"` (Element, Capability, Composition, Route, Reducer, \
		 Feature, Check, Requirement, Flag; or Element/<family>)",
	);

	Ok(Out.Finish())
}

use std::path::Path;
