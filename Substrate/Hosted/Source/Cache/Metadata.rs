//! # Hosted::Cache::Metadata: shared persisted cache summary
//!
//! ## Contract
//!
//! - `Schema` (`land.cache-metadata/1`) and `File` (`metadata`) name the one
//!   summary record written directly below a cache root; every shared cache
//!   family records the same fields through this owner.
//! - `CacheMetadata` carries the label (`Label`, the family directory name),
//!   the last collection time (`Updated`, Unix milliseconds), the number of
//!   collections (`Collects`), the measured `Usage::CacheUsageRow` sizes
//!   (`Entries`, `Entry_Bytes`, `Objects`, `Object_Bytes`, `Trees`,
//!   `Tree_Bytes`, `Leases`, `Lease_Bytes`, `Other`, `Other_Bytes`,
//!   `Total_Files`, `Total_Bytes`) and the last collection's removal counts
//!   (`Last_Evicted`, `Last_Expired`, `Last_Corrupt_Removed`,
//!   `Last_Temps_Removed`, `Last_Objects_Removed`).
//! - `Read(Root) -> Option<Struct>`: parses `<Root>/metadata` through the
//!   shared bounded `Hosted::Scan::File::Text` cache; a missing, unreadable,
//!   invalid-UTF-8, malformed, foreign-schema, unknown-key, duplicate-key or
//!   missing-key record is `None` (a corrupt summary is ignored, never
//!   trusted).
//! - `Write(Root, &Struct) -> bool`: atomically writes the record through
//!   `Hosted::File::Writes::WriteAtomicBytes`; best effort (`false` on failure).
//! - `Record(Root, Label, Last) -> bool`: reads the previous summary (or starts
//!   fresh), increments `Collects`, stamps `Updated`, copies the current
//!   `Usage::Scan(Root)` sizes and `Last` counts, then writes.
//!
//! ## Limits
//!
//! - The summary is advisory observability/accounting state; a missing or
//!   corrupt summary never changes cache hit, eviction or repair semantics.
//! - Stored as a tab-separated `key\tvalue` text record, never JSON.

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;

/// Schema tag of one shared cache metadata record.
pub const Schema: &str = "land.cache-metadata/1";

/// File name of the shared metadata record directly below a cache root.
pub const File: &str = "metadata";

/// Removal counts of one collection pass recorded in the summary.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Last {
	pub Evicted: u64,

	pub Expired: u64,

	pub Corrupt_Removed: u64,

	pub Temps_Removed: u64,

	pub Objects_Removed: u64,
}

/// One persisted cache summary: sizes, collection count and last removals.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CacheMetadata {
	pub Schema: String,

	pub Label: String,

	pub Updated: u64,

	pub Collects: u64,

	pub Entries: u64,

	pub Entry_Bytes: u64,

	pub Objects: u64,

	pub Object_Bytes: u64,

	pub Trees: u64,

	pub Tree_Bytes: u64,

	pub Leases: u64,

	pub Lease_Bytes: u64,

	pub Other: u64,

	pub Other_Bytes: u64,

	pub Total_Files: u64,

	pub Total_Bytes: u64,

	pub Last_Evicted: u64,

	pub Last_Expired: u64,

	pub Last_Corrupt_Removed: u64,

	pub Last_Temps_Removed: u64,

	pub Last_Objects_Removed: u64,
}

impl CacheMetadata {
	/// Render the record deterministically: schema line then `key\tvalue` rows.
	pub fn Encode(&self) -> String {
		let mut Text = String::from(Schema);

		Text.push('\n');

		for (Key, Value) in [
			("label", self.Label.clone()),
			("updated", self.Updated.to_string()),
			("collects", self.Collects.to_string()),
			("entries", self.Entries.to_string()),
			("entry_bytes", self.Entry_Bytes.to_string()),
			("objects", self.Objects.to_string()),
			("object_bytes", self.Object_Bytes.to_string()),
			("trees", self.Trees.to_string()),
			("tree_bytes", self.Tree_Bytes.to_string()),
			("leases", self.Leases.to_string()),
			("lease_bytes", self.Lease_Bytes.to_string()),
			("other", self.Other.to_string()),
			("other_bytes", self.Other_Bytes.to_string()),
			("total_files", self.Total_Files.to_string()),
			("total_bytes", self.Total_Bytes.to_string()),
			("last_evicted", self.Last_Evicted.to_string()),
			("last_expired", self.Last_Expired.to_string()),
			("last_corrupt_removed", self.Last_Corrupt_Removed.to_string()),
			("last_temps_removed", self.Last_Temps_Removed.to_string()),
			("last_objects_removed", self.Last_Objects_Removed.to_string()),
		] {
			Text.push_str(Key);

			Text.push('\t');

			Text.push_str(&Value);

			Text.push('\n');
		}

		Text
	}

	/// Parse one record; any unknown, duplicate or malformed row is `None`.
	pub fn Decode(Text: &str) -> Option<CacheMetadata> {
		let mut Lines = Text.lines();

		if Lines.next()? != Schema {
			return None;
		}

		let mut Out =
			CacheMetadata { Schema: Schema.to_string(), ..Self::default() };

		let mut Seen: BBTreeSet<&str> = BBTreeSet::new();

		for Line in Lines {
			if Line.is_empty() {
				continue;
			}

			let (Key, Value) = Line.split_once('\t')?;

			if Value.contains('\t') || !Seen.insert(Key) {
				return None;
			}

			match Key {
				"label" => Out.Label = Value.to_string(),

				"updated" => Out.Updated = Value.parse().ok()?,

				"collects" => Out.Collects = Value.parse().ok()?,

				"entries" => Out.Entries = Value.parse().ok()?,

				"entry_bytes" => Out.Entry_Bytes = Value.parse().ok()?,

				"objects" => Out.Objects = Value.parse().ok()?,

				"object_bytes" => Out.Object_Bytes = Value.parse().ok()?,

				"trees" => Out.Trees = Value.parse().ok()?,

				"tree_bytes" => Out.Tree_Bytes = Value.parse().ok()?,

				"leases" => Out.Leases = Value.parse().ok()?,

				"lease_bytes" => Out.Lease_Bytes = Value.parse().ok()?,

				"other" => Out.Other = Value.parse().ok()?,

				"other_bytes" => Out.Other_Bytes = Value.parse().ok()?,

				"total_files" => Out.Total_Files = Value.parse().ok()?,

				"total_bytes" => Out.Total_Bytes = Value.parse().ok()?,

				"last_evicted" => Out.Last_Evicted = Value.parse().ok()?,

				"last_expired" => Out.Last_Expired = Value.parse().ok()?,

				"last_corrupt_removed" => {
					Out.Last_Corrupt_Removed = Value.parse().ok()?;
				},

				"last_temps_removed" => {
					Out.Last_Temps_Removed = Value.parse().ok()?;
				},

				"last_objects_removed" => {
					Out.Last_Objects_Removed = Value.parse().ok()?;
				},

				_ => return None,
			}
		}

		let Required = [
			"label",
			"updated",
			"collects",
			"entries",
			"entry_bytes",
			"objects",
			"object_bytes",
			"trees",
			"tree_bytes",
			"leases",
			"lease_bytes",
			"other",
			"other_bytes",
			"total_files",
			"total_bytes",
			"last_evicted",
			"last_expired",
			"last_corrupt_removed",
			"last_temps_removed",
			"last_objects_removed",
		];

		Required.iter().all(|Key| Seen.contains(Key)).then_some(Out)
	}
}

/// The metadata record path directly below `Root`.
pub fn Path(Root: &Path) -> PathBuf { Root.join(File) }

/// Read the persisted summary; missing or corrupt is `None`.
pub fn Read(Root: &Path) -> Option<CacheMetadata> {
	let Text = crate::Scan::File::Text(&Path(Root)).ok()?;

	CacheMetadata::Decode(&Text)
}

/// Atomically write the summary; best effort.
pub fn Write(Root: &Path, Value: &CacheMetadata) -> bool {
	crate::File::Writes::WriteAtomicBytes::Fn(&Path(Root), Value.Encode().as_bytes())
		.is_ok()
}

/// Update the summary from a fresh usage scan and the last removal counts.
pub fn Record(Root: &Path, Label: &str, Last: &Last) -> bool {
	let Previous = Read(Root);

	let Usage = super::Usage::Scan(Root);

	let Value = CacheMetadata {
		Schema: Schema.to_string(),

		Label: Label.to_string(),

		Updated: crate::Time::Now_Millis::Fn(),

		Collects: Previous
			.as_ref()
			.map(|Each| Each.Collects)
			.unwrap_or(0)
			.saturating_add(1),

		Entries: Usage.Entries,

		Entry_Bytes: Usage.Entry_Bytes,

		Objects: Usage.Objects,

		Object_Bytes: Usage.Object_Bytes,

		Trees: Usage.Trees,

		Tree_Bytes: Usage.Tree_Bytes,

		Leases: Usage.Leases,

		Lease_Bytes: Usage.Lease_Bytes,

		Other: Usage.Other,

		Other_Bytes: Usage.Other_Bytes,

		Total_Files: Usage.Total_Files,

		Total_Bytes: Usage.Total_Bytes,

		Last_Evicted: Last.Evicted,

		Last_Expired: Last.Expired,

		Last_Corrupt_Removed: Last.Corrupt_Removed,

		Last_Temps_Removed: Last.Temps_Removed,

		Last_Objects_Removed: Last.Objects_Removed,
	};

	Write(Root, &Value)
}

#[cfg(test)]
mod Tests {
	use super::{CacheMetadata, Path, Read, Schema, Write};

	#[test]
	fn Round_Trip_Metadata_And_Report_Absence_For_Invalid_UTF8() {
		let Root = std::env::temp_dir()
			.join(format!("land-hosted-cache-metadata-{}", std::process::id()));

		let _ = std::fs::remove_dir_all(&Root);

		std::fs::create_dir_all(&Root).expect("temp root");

		let Value = CacheMetadata {
			Schema: Schema.to_string(),

			Label: "x".repeat(200_000),

			..CacheMetadata::default()
		};

		assert!(Write(&Root, &Value));

		let Read_Back = Read(&Root).expect("read metadata");

		assert_eq!(Read_Back.Schema, Value.Schema);

		assert_eq!(Read_Back.Label, Value.Label);

		std::fs::write(Path(&Root), [0xFFu8, b'\n']).expect("write invalid");

		assert!(Read(&Root).is_none());

		let _ = std::fs::remove_dir_all(&Root);
	}
}
