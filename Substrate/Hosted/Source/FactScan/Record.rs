//! # Hosted::FactScan::Record: one immutable cache record envelope
//!
//! ## Contract
//!
//! - `Struct<Payload>`: the envelope every cache record carries: `Schema`,
//!   `Key`, `Version`, `Relative`, `Content_SHA256`, `Kinds_SHA256`,
//!   `Enums_SHA256` and the producer's typed `Data`.
//! - `New`: builds an envelope with `Schema` set to `FactScan::Schema`.
//! - `Matches_Content`: true only when `Schema`, `Key`, `Version`, `Relative`
//!   and `Content_SHA256` all equal the lookup that produced the record.
//! - `Matches`: `Matches_Content` plus both structured digests.
//! - `Matches_Path`: true only when `Schema`, `Key`, `Version` and `Relative`
//!   equal the lookup; used by path-keyed index records whose content hash is
//!   carried inside the record rather than in the lookup.
//! - `Into_Data`: accepts the payload only when `Matches` is true; anything
//!   else is `None`, a cache miss. Payload invariants stay with the producer.
//! - `MUST` never panic on a decoded record: a corrupt or foreign record is
//!   rejected, not trusted.
//!
//! ## Limits
//!
//! - Validation is structural identity only; it does not re-run collectors or
//!   inspect the payload.
//! - A record is advisory: callers fall back to computing the value.

use serde::{Deserialize, Serialize};

/// One cache record: an identity envelope and the cached value.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FactScanRecordRow<Payload> {
	/// Record schema tag (`FactScan::Schema`).
	pub Schema: String,

	/// The content-addressed key that names this record.
	pub Key: String,

	/// The collector version the value was produced with.
	pub Version: String,

	/// The walk-relative path of the file.
	pub Relative: String,

	/// The SHA-256 of the file content the value was produced from.
	pub Content_SHA256: String,

	/// The digest of the declared fact kinds (contributions only).
	pub Kinds_SHA256: String,

	/// The digest of the merged enum/const table (contributions only).
	pub Enums_SHA256: String,

	/// The cached value.
	pub Data: Payload,
}

impl<Payload> FactScanRecordRow<Payload> {
	/// Build a record envelope with the shared schema tag.
	pub fn New(
		Key: &str,

		Version: &str,

		Relative: &str,

		Content_SHA256: &str,

		Kinds_SHA256: &str,

		Enums_SHA256: &str,

		Data: Payload,
	) -> Self {
		FactScanRecordRow {
			Schema: super::Schema.to_string(),

			Key: Key.to_string(),

			Version: Version.to_string(),

			Relative: Relative.to_string(),

			Content_SHA256: Content_SHA256.to_string(),

			Kinds_SHA256: Kinds_SHA256.to_string(),

			Enums_SHA256: Enums_SHA256.to_string(),

			Data,
		}
	}

	/// Whether the base identity (`Schema`, `Key`, `Version`, `Relative`,
	/// `Content_SHA256`) equals the lookup that produced this record.
	pub fn Matches_Content(
		&self,

		Key: &str,

		Version: &str,

		Relative: &str,

		Content_SHA256: &str,
	) -> bool {
		self.Schema == super::Schema
			&& self.Key == Key
			&& self.Version == Version
			&& self.Relative == Relative
			&& self.Content_SHA256 == Content_SHA256
	}

	/// Whether the path identity (`Schema`, `Key`, `Version`, `Relative`)
	/// equals the lookup that produced this record.
	///
	/// Path-keyed index records are looked up before the file content is read,
	/// so their content hash is stored in the envelope and checked by the
	/// producer's payload validation instead of the lookup.
	pub fn Matches_Path(
		&self,

		Key: &str,

		Version: &str,

		Relative: &str,
	) -> bool {
		self.Schema == super::Schema
			&& self.Key == Key
			&& self.Version == Version
			&& self.Relative == Relative
	}

	/// Whether every identity field equals the lookup that produced this
	/// record.
	pub fn Matches(
		&self,

		Key: &str,

		Version: &str,

		Relative: &str,

		Content_SHA256: &str,

		Kinds_SHA256: &str,

		Enums_SHA256: &str,
	) -> bool {
		self.Matches_Content(Key, Version, Relative, Content_SHA256)
			&& self.Kinds_SHA256 == Kinds_SHA256
			&& self.Enums_SHA256 == Enums_SHA256
	}

	/// Accept this record as the value of the lookup, or reject it as a miss.
	pub fn Into_Data(
		self,

		Key: &str,

		Version: &str,

		Relative: &str,

		Content_SHA256: &str,

		Kinds_SHA256: &str,

		Enums_SHA256: &str,
	) -> Option<Payload> {
		if !self.Matches(
			Key,
			Version,
			Relative,
			Content_SHA256,
			Kinds_SHA256,
			Enums_SHA256,
		) {
			return None;
		}

		Some(self.Data)
	}
}
