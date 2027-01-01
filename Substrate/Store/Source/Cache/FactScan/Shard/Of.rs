//! # LibraryStore::Cache::FactScan::Shard::Of: derive a record's shard from its Relative path
//!
//! ## Contract
//!
//! - `Relative(Relative:&str) -> Enum`: normalises `\\` to `/`, then: a leading
//!   `extensions` segment is `Extensions`; the segment immediately after a `vs`
//!   segment selects `Base`, `Editor`, `Platform`, `Workbench`, `Server` or
//!   `Code`; every other path is `Other`.
//! - An empty path (the index manifest), `vs/product/...` fixtures and unknown
//!   subtrees MUST map to `Other`.
//!
//! ## Limits
//!
//! - Mapping is path-based only; it never decodes the record payload and never
//!   inspects the filesystem.

/// The source-group shard of one walk-relative record path.
pub fn Relative(Relative: &str) -> FactScanShard {
	let Normalized = Relative.replace('\\', "/");

	let Segments: Vec<&str> = Normalized
		.split('/')
		.filter(|Each| !Each.is_empty() && *Each != ".")
		.collect();

	if Segments.first() == Some(&"extensions") {
		return FactScanShard::Extensions;
	}

	if let Some(Index) = Segments.iter().position(|Each| *Each == "vs") {
		if let Some(Group) = Segments.get(Index + 1) {
			return match *Group {
				"base" => FactScanShard::Base,

				"editor" => FactScanShard::Editor,

				"platform" => FactScanShard::Platform,

				"workbench" => FactScanShard::Workbench,

				"server" => FactScanShard::Server,

				"code" => FactScanShard::Code,

				_ => FactScanShard::Other,
			};
		}
	}

	FactScanShard::Other
}

use super::FactScanShard;
