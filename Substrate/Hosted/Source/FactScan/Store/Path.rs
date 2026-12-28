//! # Hosted::FactScan::Store::Path: where one record lives
//!
//! ## Contract
//!
//! - `Fn(<Configuration>, <Key>) -> PathBuf`: `<Directory>/records/<first two
//!   key chars>/<Key>.json`.
//!
//! ## Limits
//!
//! - The shard is the first two characters of the key; a short key keeps its
//!   whole text as the shard instead of panicking.

/// The record path for `Key` under the cache directory.
pub fn Fn(
	Configuration:&super::super::Configuration::Struct,

	Key:&str,
) -> std::path::PathBuf {

	let Shard:&str = &Key[..Key.len().min(2)];

	Configuration
		.Directory
		.join(super::super::Record_Directory)
		.join(Shard)
		.join(format!("{Key}.json"))
}
