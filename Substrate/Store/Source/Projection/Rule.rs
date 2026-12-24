//! # LibraryStore::Projection::Rule: a rail derived from other rails
//!
//! ## Contract
//!
//! - `Rule` rows `{ ID, Target, Kind, Inputs, Derivation, Digest }` MUST derive
//!   a target rail from input rails via `All`, `Any`, `Not`, `Implies` or
//!   `Unless`.
//! - `Rule::Apply::Fn` MUST fold rules over existing rails to a bounded fixed
//!   point, append `Touch` rows only on state change, and refuse an absent
//!   input rail or a cycle.
//! - A rule without an id, target, kind or input, or with a kind outside the
//!   five, MUST be refused.
//!
//! ## Limits
//!
//! - Rows are self-sealing over `ID|Target|Kind|Inputs`; a digest that does not
//!   match the row, a kind outside the five, an absent input rail or an
//!   unreached fixed point is refused.
//!
//! - No hand-spelled per-surface flags; derived flags are rules in the store.
//! - Schema index: declares the children `Apply`, `Digest` and `Validate`;
//!   callers name the leaves `Rule::Apply::Fn`, `Rule::Digest::Fn` and
//!   `Rule::Validate::Fn`.

#[path = "Rule/Apply.rs"]
pub mod Apply;

#[path = "Rule/Digest.rs"]
pub mod Digest;

#[path = "Rule/Validate.rs"]
pub mod Validate;

Family! {

	Rule,

	Schema: "Land.Knowledge.Rule/dev",

	Table: Tabular::Storage::Table::Host::Surface::Rule::Const,

	Title: "Rules",

	Projection: "rules",

	Key_Mode: Summary,

	Field {
		/// Stable rule id (`Telemetry.Marks`, ...).
		ID: String,

		/// The target rail id the rule derives (`Rail/Feature/...`).
		Target: String,

		/// `All` | `Any` | `Not` | `Implies` | `Unless`.
		Kind: String,

		/// The input rail ids, in the order the kind reads them.
		Inputs: Vec<String>,

		/// What produced this rule.
		Derivation: String,

		/// SHA-256 over `ID|Target|Kind|Inputs`.
		Digest: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Vec::new(),

	Validate: |Store: &std::path::Path, Each: &Type| {
		Validate::Fn(Store, Each)
	},

	Message: "every rule names its id, target, kind, inputs and digest",
}
