//! # LibraryStore::Cache::FactScan::Shard::Enum: closed upstream source groups of the fact-scan cache
//!
//! ## Contract
//!
//! - `FactScanShard`: the closed set of source-group shards: `Base`, `Editor`,
//!   `Platform`, `Workbench`, `Extensions`, `Server`, `Code`, `Other`.
//! - `Name(&self) -> &'static str`: the lowercase directory name of the shard
//!   (`base`, `editor`, `platform`, `workbench`, `extensions`, `server`,
//!   `code`, `other`).
//!
//! ## Limits
//!
//! - Groups follow upstream VS Code source roots only; unknown paths and the
//!   pathless index manifest belong to `Other`.

/// One upstream source-group shard of the fact-scan cache.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FactScanShard {

	/// `vs/base` and its upstream subtree.
	Base,

	/// `vs/editor` and its upstream subtree.
	Editor,

	/// `vs/platform` and its upstream subtree.
	Platform,

	/// `vs/workbench` and its upstream subtree.
	Workbench,

	/// The top-level `extensions` tree.
	Extensions,

	/// `vs/server` and its upstream subtree.
	Server,

	/// `vs/code` and its upstream subtree.
	Code,

	/// Every other path, the pathless manifest and undecodable/foreign records.
	Other,
}

impl FactScanShard {

	/// The lowercase directory name of this shard.
	pub fn Name(&self) -> &'static str {
		match self {
			FactScanShard::Base => "base",

			FactScanShard::Editor => "editor",

			FactScanShard::Platform => "platform",

			FactScanShard::Workbench => "workbench",

			FactScanShard::Extensions => "extensions",

			FactScanShard::Server => "server",

			FactScanShard::Code => "code",

			FactScanShard::Other => "other",
		}
	}
}
