//! # LibraryStore::Workflow::Witness: one macro per symptom probe
//!
//! ## Contract
//!
//! - `Witness!` MUST emit a module with its check id, `Requirement` row and
//!   `Probe` function; the probe body is the only authored code.
//! - A witness without an element, subject, expected value or gate MUST be
//!   refused.
//! - A probe MUST be `Fn(&Path) -> Result<(), String>`; the generated `Probe`
//!   only calls the authored closure.
//!
//! ## Limits
//!
//! - One declaration keeps the id, requirement and probe together; no second
//!   hand-written site.
//! - Declaration only; the workaround row names the witness.

/// Declare one witness: `ID`, `Requirement()` and `Probe(Store)`. Invoke it
/// inside its own module (`pub mod <Name> { Witness! { ... } }`) so two
/// witnesses do not share item names.
#[macro_export]
macro_rules! Witness {
	(
		Name:
		$Name:ident,Element:
		$Element:literal,Subject:
		$Subject:literal,Expected:
		$Expected:literal,Gate:
		$Gate:literal,Probe:
		$Probe:expr $(,)?
	) => {
		/// The witness check id.
		pub const ID: &str = stringify!($Name);

		/// The requirement row this witness declares (status `Open`).
		pub fn Requirement() -> $crate::Projection::Requirement::Type {
			$crate::Projection::Requirement::Type {
				Element: $Element.to_string(),

				ID: ID.to_string(),

				Subject: $Subject.to_string(),

				Predicate: ID.to_string(),

				Expected: $Expected.to_string(),

				Gate: $Gate.to_string(),

				Source: String::from("Witness!"),

				Status: String::from("Open"),
			}
		}

		/// Run the authored probe body.
		pub fn Probe(Store: &std::path::Path) -> Result<(), String> {
			let Run = $Probe;

			Run(Store)
		}
	};
}
