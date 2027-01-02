//! # Hosted::ErrorTaxonomy::Failure::From_Text: build one failure from free text

impl super::Struct {
	/// Build a failure from free text: `Fallback` supplies the code when the
	/// text carries no recognizable code or phrase; the text is preserved.
	pub fn From_Text(Text: impl Into<String>, Fallback: &str) -> Self {
		let Text = Text.into();

		let Entry = super::super::Lookup::Classify_Text::Fn(&Text, Fallback);

		super::Struct {
			Code: Entry.Code,

			Category: Entry.Category,

			Severity: Entry.Severity,

			Message: Text.clone(),

			Raw: Some(Text),

			Raw_Code: None,
		}
	}
}
