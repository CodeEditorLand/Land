//! # LibraryStore::Cache::FactScan::Write: stateless write of one cached record
//!
//! ## Contract
//!
//! - `Fn(<Configuration>, <Record>) -> Result<bool, String>`: opens a short
//!   strict `Session`, buffers the record, commits it explicitly and drops the
//!   session; returns `Ok(true)` when the stored record bytes changed or were
//!   created, `Ok(false)` when the exact record bytes were already stored.
//! - `MUST` refuse a record whose `Schema` is not `Hosted::FactScan::Schema` or
//!   whose `Key` is empty.
//!
//! ## Limits
//!
//! - One writer per database: a scan that writes from parallel workers opens
//!   one `Session` and calls `Session::Write`/`Session::Flush` instead of
//!   reopening per worker. A writer refusal is returned to the caller.

/// Write one record atomically, healing a differing record under the same key.
pub fn Fn(
	Configuration: &Hosted::FactScan::Configuration::FactScanConfigurationRow,

	Record: &super::Record::Envelope,
) -> Result<bool, String> {
	let Session = super::Session::Open(Configuration)?;

	let Changed = Session.Write(Record)?;

	Session.Flush()?;

	Ok(Changed)
}
