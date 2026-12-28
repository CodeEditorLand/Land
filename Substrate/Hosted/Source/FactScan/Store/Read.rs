//! # Hosted::FactScan::Store::Read: decode one record or miss
//!
//! ## Contract
//!
//! - `Fn(<Configuration>, <Key>) -> Option<Record::Struct<Payload>>`: reads
//!   `Path::Fn(Configuration, Key)` and decodes it; a missing, unreadable or
//!   undecodable record is `None`.
//! - `MUST` treat every external-data failure (missing file, I/O error,
//!   malformed JSON, foreign schema) as a miss, never as an error of the scan.
//!
//! ## Limits
//!
//! - Identity and payload validation belong to `Record::Struct::Matches` /
//!   `Into_Data` and the producer's validation, not here.

use serde::de::DeserializeOwned;

/// Read and decode one cache record, or return `None` on any failure.
pub fn Fn<Payload:DeserializeOwned>(
	Configuration:&super::super::Configuration::Struct,

	Key:&str,
) -> Option<super::super::Record::Struct<Payload>> {

	let Path = super::Path::Fn(Configuration, Key);

	let Bytes = std::fs::read(&Path).ok()?;

	let Record:super::super::Record::Struct<Payload> =
		serde_json::from_slice(&Bytes).ok()?;

	if Record.Schema != super::super::Schema {
		return None;
	}

	Some(Record)
}
