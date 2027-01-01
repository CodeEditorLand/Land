//! # LibraryStore::Foundation::Eval::Value::Derived: evaluate a derived key through `Derived::Eval`
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Family>, <ID>) -> Result<String, String>`: evaluates a
//!   `Rail`, `Position`, `Manifest` or `Feature` key through `Derived::Eval`
//!   and reports the value, its inputs, the reducer and the digest.
//!
//! ## Limits
//!
//! - Reads the derived value only; the reducer is not run here.

/// Evaluate a derived key to its value text.
pub fn Fn(Store: &Path, Family: &str, ID: &str) -> Result<String, String> {
	let Value = crate::Lifecycle::Derived::Eval::Fn(Store, Family, ID)?;

	let mut Inputs = Hosted::Text::Builder::TextBuilderRow::New();

	for (Index, (Name, Digest)) in Value.Inputs.iter().enumerate() {
		if Index > 0 {
			Inputs.Char(',');
		}

		Inputs.Text(Name);

		Inputs.Char('@');

		Inputs.Text(Digest);
	}

	let mut Report = Hosted::Text::Builder::TextBuilderRow::New();

	Report.Text("value ");

	Report.Text(&Value.Text);

	Report.Text(" inputs=");

	Report.Text(&Inputs.Finish());

	Report.Text(" by=");

	Report.Text(&Value.By);

	Report.Text(" digest=");

	Report.Text(&Value.Digest);

	Ok(Report.Finish())
}

use std::path::Path;
