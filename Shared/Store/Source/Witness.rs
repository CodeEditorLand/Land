//! # Store::Witness: one macro per symptom probe
//!
//! ## What this is
//!
//! The `Witness!` macro: one invocation emits a witness module with its check
//! id, its `Requirement` row and its `Probe` function. The probe body is the
//! only authored code.
//!
//! ## Why it exists
//!
//! A workaround row names a `Witness` that observes its symptom in its regime.
//! Writing the id, the requirement row and the probe by hand at three sites
//! lets them drift; one declaration keeps the id, the requirement and the probe
//! together.
//!
//! ## What it refuses
//!
//! - A witness without an element, subject, expected value or gate: the
//!   requirement it emits would name nothing.
//! - A probe that is not a `Fn(&Path) -> Result<(), String>`: the generated
//!   `Probe` only calls the authored closure.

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
		pub const ID:&str = stringify!($Name);

		/// The requirement row this witness declares (status `Open`).
		pub fn Requirement() -> $crate::Requirement::Type {
			$crate::Requirement::Type {
				Element:$Element.to_string(),

				Id:ID.to_string(),

				Subject:$Subject.to_string(),

				Predicate:ID.to_string(),

				Expected:$Expected.to_string(),

				Gate:$Gate.to_string(),

				Source:String::from("Witness!"),

				Status:String::from("Open"),
			}
		}

		/// Run the authored probe body.
		pub fn Probe(Store:&std::path::Path) -> Result<(), String> {
			let Run = $Probe;

			Run(Store)
		}
	};
}
