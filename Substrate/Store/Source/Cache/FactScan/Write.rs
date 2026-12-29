//! # LibraryStore::Cache::FactScan::Write: stateless write of one cached record
//!
//! ## Contract
//!
//! - `Fn<Payload>(<Configuration>, <Record>) -> Result<bool, String>`: opens a
//!   short `Session`, writes the record atomically and drops the session;
//!   returns `Ok(true)` when the stored record bytes changed or were created,
//!   `Ok(false)` when the exact record bytes were already stored.
//! - `MUST` refuse a record whose `Schema` is not `Hosted::FactScan::Schema`
//!   or whose `Key` is empty.
//!
//! ## Limits
//!
//! - One writer per database: a scan that writes from parallel workers opens
//!   one `Session` and calls `Session::Write` instead of reopening per worker.

/// Write one record atomically, healing a differing record under the same key.
pub fn Fn<Payload:serde::Serialize>(
	Configuration:&Hosted::FactScan::Configuration::Struct,

	Record:&Hosted::FactScan::Record::Struct<Payload>,
) -> Result<bool, String> {
	let Session = super::Session::Open(Configuration)?;

	Session.Write(Record)
}
