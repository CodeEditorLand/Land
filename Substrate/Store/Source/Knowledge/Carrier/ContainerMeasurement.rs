//! # LibraryStore::Knowledge::ContainerMeasurement: one persisted Container-typed measurement
//!
//! ## Contract
//!
//! - `ContainerMeasurement` rows `{ ID, Subject, Dimension, Unit, Count,
//!   Weight, Ratio, Score, Provenance, SourceDigest }` MUST record one
//!   measurement of a Container through the canonical `Carrier` measurement
//!   value types: closed `ContainerDimension`, single unit `ContainerUnit` (1
//!   C), `ContainerCount`, `ContainerWeight`, `ContainerRatio` and
//!   `ContainerScore`.
//! - `ID`, `Subject` and `Provenance` MUST be non-empty; the ratio and score
//!   MUST pass their canonical validators; `SourceDigest` MUST be empty or 64
//!   hex characters.
//! - Rows MUST be declared through `Family!` (`Projection:
//!   "container_measurements"`); a row not matching the declared fields MUST be
//!   refused at write.
//!
//! ## Limits
//!
//! - Declaration only; `Family!` derives the typed read/write surface.
//! - Count, weight and ratio stay distinct typed quantities: never mixed
//!   without conversion, never an ad-hoc counter.

Family! {

	ContainerMeasurement,

	Schema: "Land.Knowledge.ContainerMeasurement/dev",

	Table: Tabular::Storage::Table::Knowledge::ContainerMeasurement::Const,

	Title: "ContainerMeasurements",

	Projection: "container_measurements",

	Field {
		/// Stable measurement identity.
		ID: String,

		/// Measured Container identity.
		Subject: String,

		/// Closed measurement dimension.
		Dimension: Carrier::ContainerDimension::Enum,

		/// The single Container unit (1 C).
		Unit: Carrier::ContainerUnit,

		/// Typed Container count in C.
		Count: Carrier::ContainerCount,

		/// Typed Container weight in C.
		Weight: Carrier::ContainerWeight,

		/// Typed Container ratio (coverage/fulfillment/progress).
		Ratio: Carrier::ContainerRatio,

		/// Typed weighted Container score.
		Score: Carrier::ContainerScore,

		/// Producing verb or binary.
		Provenance: String,

		/// SHA-256 of the measurement inputs, or empty.
		SourceDigest: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty()

			|| Each.Subject.is_empty()

			|| Each.Provenance.is_empty()

		{
			return Err(String::from(
				"a container measurement needs an id, a subject and a provenance",
			));
		}

		Each.Ratio.Validate()?;

		Each.Score.Validate()?;

		if !Each.SourceDigest.is_empty()

			&& (Each.SourceDigest.len() != 64
				|| !Each
					.SourceDigest
					.bytes()
					.all(|Byte| Byte.is_ascii_hexdigit()))

		{
			return Err(format!(
				"container measurement `{}` source digest must be 64 hex characters or empty",

				Each.ID
			));
		}

		Ok(())
	},

	Message: "every container measurement names its id, subject, closed dimension, unit C, typed quantities and provenance",
}

/// Every measurement row of one Container subject, in key order.
pub fn For_Subject(
	Store: &std::path::Path,

	Subject: &str,
) -> Result<Vec<Type>, String> {
	Ok(Read(Store)?
		.into_iter()
		.filter(|Each| Each.Subject == Subject)
		.collect())
}
