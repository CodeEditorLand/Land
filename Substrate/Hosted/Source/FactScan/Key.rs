//! # Hosted::FactScan::Key: the content-addressed key of one cached file
//!
//! ## Contract
//!
//! - `Of(Schema, Kind, Version, Relative, Content_SHA256, Extras) -> String`:
//!   lowercase SHA-256 over the schema, the producer's kind tag, the collector
//!   version, the walk-relative path, the file content SHA-256 and each extra
//!   digest, separated by NUL bytes.
//! - `MUST` keep the field order stable: `schema`, `kind`, `version`,
//!   `relative`, `content`, then the caller's extras in order.
//!
//! ## Limits
//!
//! - Keys are strings; `Store::Cache::FactScan` uses one directly as the redb
//!   key of the typed cache record.
//! - The schema tag, kind tag and field separators are NUL bytes, which cannot
//!   occur in a relative path, a hex digest or a version string.

/// The content-addressed cache key of one file.
pub fn Of(
	Schema: &str,

	Kind: &str,

	Version: &str,

	Relative: &str,

	Content_SHA256: &str,

	Extras: &[&str],
) -> String {
	let mut Material =
		format!("{Schema}\0{Kind}\0{Version}\0{Relative}\0{Content_SHA256}");

	for Extra in Extras {
		Material.push('\0');

		Material.push_str(Extra);
	}

	crate::Digest::Bytes::Fn(Material.as_bytes())
}
