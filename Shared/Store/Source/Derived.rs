//! # Store::Derived: derived values evaluated with provenance
//!
//! ## What this is
//!
//! `Derived::Eval(Store, Family, Id)` evaluates a key whose value is not a
//! stored row but the output of a reducer: `Rail/<id>` (from `Rail::Reduce`)
//! and `Position/<family>` (from `Position::Derive`). The result names the
//! value, the input tables with their digests, and the reducer that produced it.
//!
//! ## Why it exists
//!
//! Asking for a derived value used to mean running a reducer and reading the
//! table it wrote. The value is the same; naming its inputs makes the answer
//! checkable.
//!
//! ## What it refuses
//!
//! - A key with no derived evaluator: refused by name.
//! - An id the reducer does not produce: named as absent.

use std::path::Path;

/// One derived value: the text, its input tables with digests, and the reducer.
pub struct Value {
	pub Text:String,

	pub Inputs:Vec<(String, String)>,

	pub Digest:String,

	pub By:String,
}

/// Evaluate one derived key (`Rail/<id>`, `Position/<family>`).
pub fn Eval(Store:&Path, Family:&str, Id:&str) -> Result<Value, String> {
	match Family {
		"Rail" => {
			let Capabilities = crate::Capability::Read(Store).unwrap_or_default();

			let Compositions = crate::Composition::Read(Store).unwrap_or_default();

			let Routes = crate::Route::Read(Store).unwrap_or_default();

			let Active = crate::Selection::Active(Store)?.Composition;

			let Existing = crate::Rail::Read(Store).unwrap_or_default();

			let (Rows, _) = crate::Rail::Reduce(
				&Capabilities,
				&Compositions,
				&Routes,
				&Active,
				&Existing,
			)?;

			let Row = Rows
				.into_iter()
				.find(|Each| Each.Id == Id)
				.ok_or_else(|| format!("eval: rail `{Id}` is absent"))?;

			let Text = format!(
				"Rail {} state={} seq={} digest={}",
				Row.Id, Row.State, Row.Seq, Row.Digest
			);

			let Inputs = vec![
				(
					String::from("Capability"),
					crate::Family::Table_Digest(Store, "Capability")?,
				),
				(
					String::from("Composition"),
					crate::Family::Table_Digest(Store, "Composition")?,
				),
				(
					String::from("Route"),
					crate::Family::Table_Digest(Store, "Route")?,
				),
				(
					String::from("Selection"),
					crate::Family::Table_Digest(Store, "Selection")?,
				),
			];

			Ok(Value {
				Digest:crate::Model::Digest_Of(&Text),

				Text,

				Inputs,

				By:String::from("Rail::Reduce"),
			})
		},

		"Position" => {
			let Rows = crate::Position::Derive(Store)?;

			let Row = Rows
				.into_iter()
				.find(|Each| Each.Family == Id)
				.ok_or_else(|| format!("eval: position `{Id}` is absent"))?;

			let Text = format!(
				"Position {} family={} discovered={} modelled={} generated={} implemented={} gap={}",
				Row.Family,
				Row.Family,
				Row.Discovered,
				Row.Modelled,
				Row.Generated,
				Row.Implemented,
				Row.Gap
			);

			let Inputs = vec![(
				String::from("Family"),
				crate::Family::Table_Digest(Store, "Position")?,
			)];

			Ok(Value {
				Digest:crate::Model::Digest_Of(&Text),

				Text,

				Inputs,

				By:String::from("Position::Derive"),
			})
		},

		_ => Err(format!(
			"eval: `{Family}/{Id}` has no derived evaluator"
		)),
	}
}
