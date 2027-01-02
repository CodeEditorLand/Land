//! # Hosted::ErrorTaxonomy::Failure::From_Code: build one failure from a stable code

impl super::Struct {
	/// Build a failure from a stable code (unknown codes resolve to the
	/// catch-all and keep the original code in `Raw_Code`).
	pub fn From_Code(Code: &str, Values: &[(&str, &str)]) -> Self {
		match Find::Fn(Code) {
			Some(Entry) => {
				super::Struct {
					Code: Entry.Code,

					Category: Entry.Category,

					Severity: Entry.Severity,

					Message: Entry.Render_Default(Values),

					Raw: None,

					Raw_Code: None,
				}
			},

			None => {
				let Entry = Unknown::Fn();

				super::Struct {
					Code: Entry.Code,

					Category: Entry.Category,

					Severity: Entry.Severity,

					Message: Entry.Render_Default(&[("Description", Code)]),

					Raw: None,

					Raw_Code: Some(Code.to_string()),
				}
			},
		}
	}
}

use super::super::Lookup::Find;
use super::super::Lookup::Unknown;
