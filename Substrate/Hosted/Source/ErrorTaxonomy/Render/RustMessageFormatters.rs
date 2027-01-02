//! # Hosted::ErrorTaxonomy::Render::RustMessageFormatters: generated Rust formatter accessors appended to the checked-in `Code` projection

/// Generated Rust formatter accessors appended to the checked-in `Code`
/// projection.
pub(super) const Const: &str = r#"
impl Code {
	/// Stable NLS key for the default message template.
	pub fn NLS_Key(self) -> String {
		Hosted::ErrorTaxonomy::Catalog::NLS_Key::Fn(self.As_Str())
	}

	/// Default message template for this code.
	pub fn Default_Template(self) -> &'static str {
		self.Entry().Message
	}

	/// Declared field names of the default template, in first-seen order.
	pub fn Fields(self) -> Vec<&'static str> {
		Hosted::ErrorTaxonomy::Message::Field_Names::Fn(self.Entry())
	}

	/// Render the default message template with `{Placeholder}` values; unknown placeholders stay verbatim.
	pub fn Render_Default(self, Values: &[(&str, &str)]) -> String {
		Hosted::ErrorTaxonomy::Message::Render_Message::Fn(self.Entry(), Values)
	}

	/// Telemetry event template for this code; empty when it is not telemetry-emitted.
	pub fn Telemetry_Event(self) -> &'static str {
		Hosted::ErrorTaxonomy::Catalog::Telemetry_Event::Fn(self.Severity())
	}

	/// Structured log projection tag for this code.
	pub fn Log_Tag(self) -> &'static str {
		Hosted::ErrorTaxonomy::Catalog::Log_Tag::Fn(self.As_Str())
	}
}

#[cfg(test)]
mod Message_Catalog_Test {
	use super::*;

	/// Every formatter accessor reads the one taxonomy owner rather than a
	/// second literal: NLS key, default template, field names, telemetry event
	/// and log tag all agree with `Hosted::ErrorTaxonomy` for every code.
	#[test]
	fn Formatter_Accessors_Read_The_One_Taxonomy() {
		for Each in Code::All {
			let Entry = Each.Entry();

			assert_eq!(Each.NLS_Key(), Hosted::ErrorTaxonomy::Catalog::NLS_Key::Fn(Each.As_Str()));

			assert_eq!(Each.Default_Template(), Entry.Message);

			assert!(!Each.Default_Template().is_empty(), "{}", Each.As_Str());

			assert_eq!(Each.Fields(), Hosted::ErrorTaxonomy::Message::Field_Names::Fn(Entry));

			assert_eq!(
				Each.Telemetry_Event(),
				Hosted::ErrorTaxonomy::Catalog::Telemetry_Event::Fn(Each.Severity())
			);

			assert_eq!(
				Each.Log_Tag(),
				Hosted::ErrorTaxonomy::Catalog::Log_Tag::Fn(Each.As_Str())
			);
		}
	}

	/// Rendering replaces known placeholders with the supplied values and keeps
	/// unknown placeholders verbatim (absence/fallback behavior).
	#[test]
	fn Render_Default_Substitutes_And_Preserves_Unknown_Placeholders() {
		let Fields = Code::FileSystemNotFound.Fields();

		assert!(!Fields.is_empty());

		let First = Fields[0];

		let Rendered = Code::FileSystemNotFound.Render_Default(&[(First, "value-1")]);

		assert!(!Rendered.contains(&format!("{{{First}}}")), "{Rendered}");

		assert!(Rendered.contains("value-1"), "{Rendered}");

		let Unknown = Code::FileSystemNotFound.Render_Default(&[("NoSuchField", "x")]);

		assert_eq!(Unknown, Code::FileSystemNotFound.Default_Template());
	}
}
"#;
