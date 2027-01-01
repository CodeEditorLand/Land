//! # LibraryStore::Foundation::Eval::Kind::Element: evaluate an Element name to the rows it owns
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Element>, <Only>) -> Result<String, String>`: evaluates an
//!   Element name to the rows it owns; `Only` filters one family (`features`,
//!   `reducers`, `routes`, `capabilities`, `requirements`) or `all`.
//!
//! ## Limits
//!
//! - Matches the Element name case-insensitively; reads only the requested
//!   families.

/// Evaluate an Element name to the rows it owns.
pub fn Fn(Store: &Path, Element: &str, Only: &str) -> Result<String, String> {
	// Element names are ASCII identifiers, so `eq_ignore_ascii_case` matches
	// what `to_lowercase()` did without allocating per row.
	let Want = |Family: &str| Only == "all" || Only == Family;

	let Features: Vec<_> = if Want("features") {
		crate::Contract::Feature::Read(Store)?
			.into_iter()
			.filter(|Each| Each.Element.eq_ignore_ascii_case(Element))
			.collect()
	} else {
		Vec::new()
	};

	let Reducers: Vec<_> = if Want("reducers") {
		crate::Flow::Reducer::Read(Store)?
			.into_iter()
			.filter(|Each| Each.Element.eq_ignore_ascii_case(Element))
			.collect()
	} else {
		Vec::new()
	};

	let Routes: Vec<_> = if Want("routes") {
		crate::Contract::Route::Read(Store)?
			.into_iter()
			.filter(|Each| Each.Owner.eq_ignore_ascii_case(Element))
			.collect()
	} else {
		Vec::new()
	};

	let Capabilities: Vec<_> = if Want("capabilities") {
		crate::Contract::Capability::Read(Store)?
			.into_iter()
			.filter(|Each| Each.Provided_By.eq_ignore_ascii_case(Element))
			.collect()
	} else {
		Vec::new()
	};

	let Requirement: Vec<_> = if Want("requirement") {
		crate::Projection::Requirement::Read(Store)?
			.into_iter()
			.filter(|Each| Each.Element.eq_ignore_ascii_case(Element))
			.collect()
	} else {
		Vec::new()
	};

	let Total = Features.len()
		+ Reducers.len()
		+ Routes.len()
		+ Capabilities.len()
		+ Requirement.len();

	if Total == 0 {
		let mut Report = Hosted::Text::Builder::TextBuilderRow::New();

		Report.Text("eval: `");

		Report.Text(Element);

		Report.Text("` owns no rows for `");

		Report.Text(Only);

		Report.Text("` (try `keys` for the key families)");

		return Ok(Report.Finish());
	}

	let mut Out = Hosted::Text::Builder::TextBuilderRow::New();

	Out.Text("eval ");

	Out.Text(Element);

	Out.Char('/');

	Out.Text(Only);

	Out.Text(" -> ");

	Out.Text(&Total.to_string());

	Out.Text(" row(s)");

	for Each in &Features {
		Out.Char('\n');

		Out.Text("  feature      ");

		Out.Text(&Each.ID);

		Out.Text(" type=");

		Out.Text(if Each.Type.is_empty() { "hole" } else { &Each.Type });

		Out.Text(" rails=");

		Out.Text(&Each.Rails.join(","));
	}

	for Each in &Reducers {
		Out.Char('\n');

		Out.Text("  reducer      ");

		Out.Text(&Each.ID);

		Out.Text(" kind=");

		Out.Text(&Each.Kind);
	}

	for Each in &Routes {
		Out.Char('\n');

		Out.Text("  route        ");

		Out.Text(&Each.Command);

		Out.Text(" handler=");

		Out.Text(&Each.Handler);

		Out.Text(" capability=");

		Out.Text(&Each.Capability);

		Out.Text(" state=");

		Out.Text(&Each.State);
	}

	for Each in &Capabilities {
		Out.Char('\n');

		Out.Text("  capability   ");

		Out.Text(&Each.ID);

		Out.Text(" compiled=");

		Out.Text(&Each.Compiled.to_string());

		Out.Text(" feature=");

		Out.Text(&Each.Feature);
	}

	for Each in &Requirement {
		Out.Char('\n');

		Out.Text("  requirement  ");

		Out.Text(&Each.ID);

		Out.Text(" status=");

		Out.Text(&Each.Status);

		Out.Text(" gate=");

		Out.Text(&Each.Gate);
	}

	Ok(Out.Finish())
}

use std::path::Path;
