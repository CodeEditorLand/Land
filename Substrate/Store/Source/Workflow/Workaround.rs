//! # LibraryStore::Workflow::Workaround: declared symptoms with a cause and a retirement
//!
//! ## Contract
//!
//! - `Workaround` rows MUST record one declared override: kind (`Mechanism`,
//!   `Product`, `Workaround`), regime, improper mechanism (`Cause`), fix
//!   (`Retire`), `Witness` and status.
//! - A row without an element, kind, cause or retirement condition MUST be
//!   refused.
//!
//! ## Limits
//!
//! - Rows MUST be declared through `Family!` (`Projection: "workarounds"`,
//!   `Key_Mode: Summary`).
//! - A gate MUST fail when the cause is fixed and the workaround remains; a row
//!   without a witness, or a kind/status outside the declared sets, is refused.
//! - A regime token outside the declared `Compositional::Regime` axes.

Family! {

	Workaround,

	Schema: "Land.Knowledge.Workaround/dev",

	Table: Tabular::Storage::Table::Model::Policy::Workaround::Const,

	Title: "Workarounds",

	Projection: "workarounds",

	Key_Mode: Summary,

	Field {
		/// Stable identity of the workaround.
		ID: String,

		/// The Element that executes it.
		Element: String,

		/// `Mechanism`, `Product` or `Workaround`.
		Kind: String,

		/// The regimes it is active in (empty means every regime).
		Regime: Vec<String>,

		/// The module, selector or artefact it touches.
		Target: String,

		/// The mechanism that applies it (`rewrite`, `insert`, `substitute`, ...).
		Mechanism: String,

		/// The improper mechanism that causes the workaround (obligation id).
		Cause: String,

		/// The fix or check that removes it.
		Retire: String,

		/// The probe that observes the symptom in its regime.
		Witness: String,

		/// Evidence in the built output (marker, digest).
		Evidence: String,

		/// `Open`, `Retiring` or `Retired`.
		Status: String,

		/// The derivation that produced this row.
		Derivation: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		Operational::Seal::Require::Fn(
			"a workaround",

			&[
				("Id", &Each.ID),

				("Element", &Each.Element),

				("Kind", &Each.Kind),

				("Cause", &Each.Cause),

				("Retire", &Each.Retire),

				("Witness", &Each.Witness),
			],
		)?;

		Compositional::Regime::Check(&Each.Regime)?;

		match Each.Kind.as_str() {
			"Mechanism" | "Product" | "Workaround" => {},

			Other => {
				return Err(format!(
					"workaround {} has unknown kind `{Other}`",

					Each.ID
				));
			},
		}

		match Each.Status.as_str() {
			"Open" | "Retiring" | "Retired" => {},

			Other => {
				return Err(format!(
					"workaround {} has unknown status `{Other}`",

					Each.ID
				));
			},
		}

		Ok(())
	},

	Message: "every workaround names its element, kind, regime, cause, retirement, witness and status",
}

#[path = "Workaround/Write_With.rs"]
pub mod Write_With;

#[path = "Workaround/Unresolved.rs"]
pub mod Unresolved;

#[path = "Workaround/Stale.rs"]
pub mod Stale;

#[path = "Workaround/Census.rs"]
pub mod Census;

