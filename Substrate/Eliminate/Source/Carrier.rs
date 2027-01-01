//! # Eliminate::Carrier: canonical Container rows for inlining options and failures
//!
//! ## Contract
//!
//! - `OptionsKind` is owned by `Contract::Options` (its `CarrierFailureBody` is the
//!   Kind::Body); `OptionsRow` re-exports the canonical row alias.
//! - `FailureKind` is the canonical Container subject for one inlining failure;
//!   `Failure_From(&Contract::Error::ContractErrorEnum)` projects the closed error into its
//!   canonical row; each row is countable as 1 C.
//!
//! ## Limits
//!
//! - Row projection only; parsing, analysis, splicing and emission stay in the
//!   existing modules.

/// Canonical inlining-options Kind alias.
pub type OptionsKind = crate::Contract::Options::OptionsKind;

/// Canonical inlining-options Container row alias.
pub type OptionsRow = crate::Contract::Options::ContractOptionsRow;

/// Typed body of one inlining failure row.
pub mod FailureBody {
	/// One inlining failure row body.
	#[derive(Debug, Clone, PartialEq, Eq, Default)]
	pub struct CarrierFailureBody {
		/// Failing file path.
		pub Path: String,

		/// Closed failure stage (`Parse`, `Script` or `Write`).
		pub Stage: String,

		/// Failure source or diagnostic text.
		pub Source: String,

		/// Producing verb or binary.
		pub Provenance: String,
	}
}

/// Validates one inlining failure row body.
pub fn Validate_Failure(
	Body: &FailureBody::CarrierFailureBody,
) -> Result<(), String> {

	if Body.Path.trim().is_empty() || Body.Stage.trim().is_empty() {
		return Err(String::from("failure: path and stage must not be empty"));
	}

	Ok(())
}

::Carrier::Define_Container_Kind!(
	FailureKind,

	"Failure",

	FailureBody::CarrierFailureBody,

	Validate_Failure
);

/// Canonical inlining failure Container row alias.
pub type FailureRow = ::Carrier::Container<FailureKind>;

/// Projects one inlining failure into its canonical Container row.
pub fn Failure_From(
	Failure: &crate::Contract::Error::ContractErrorEnum,
) -> FailureRow {

	let (Path, Stage, Source) = match Failure {
		crate::Contract::Error::ContractErrorEnum::Parse { Path, Source } => {
			(Path.clone(), "Parse", format!("{Source}"))
		},

		crate::Contract::Error::ContractErrorEnum::Script { Path, Source } => {
			(Path.clone(), "Script", Source.clone())
		},

		crate::Contract::Error::ContractErrorEnum::Write { Path, Source } => {
			(Path.clone(), "Write", Source.clone())
		},
	};

	FailureKind::Row_Of(
		format!("{Stage}:{Path}"),

		FailureBody::CarrierFailureBody {
			Path,
			Stage: Stage.to_string(),
			Source,
			Provenance: String::from("Eliminate::Contract"),
		},
	)
}

use ::Carrier::ContainerRow;
