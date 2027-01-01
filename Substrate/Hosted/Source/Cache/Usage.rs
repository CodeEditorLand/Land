//! # Hosted::Cache::Usage: shared on-disk size accounting for one cache root
//!
//! ## Contract
//!
//! - `CacheUsageRow` is the measured usage of one cache root: `Entries` /
//!   `Entry_Bytes` (files below `entries/`), `Objects` / `Object_Bytes` (below
//!   `objects/`), `Trees` / `Tree_Bytes` (below `trees/`), `Leases` /
//!   `Lease_Bytes` (below `leases/`), `Other` / `Other_Bytes` (every other
//!   directory and root file), `Total_Files` and `Total_Bytes` (all regular
//!   files below the root).
//! - `Scan(Root) -> Struct`: walks the root recursively without following
//!   symlinks; an absent or unreadable root is all zero.
//! - `Line(&self) -> String`: one tab-free `key=value` diagnostic line.
//!
//! ## Limits
//!
//! - Metadata only (file lengths, never content reads); a concurrent writer can
//!   make a snapshot approximate, which is sufficient for accounting and GC.

use std::path::Path;

/// Measured on-disk usage of one cache root.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CacheUsageRow {

	pub Entries:u64,

	pub Entry_Bytes:u64,

	pub Objects:u64,

	pub Object_Bytes:u64,

	pub Trees:u64,

	pub Tree_Bytes:u64,

	pub Leases:u64,

	pub Lease_Bytes:u64,

	pub Other:u64,

	pub Other_Bytes:u64,

	pub Total_Files:u64,

	pub Total_Bytes:u64,
}

impl CacheUsageRow {

	/// Render one tab-free `key=value` diagnostic line.
	pub fn Line(&self) -> String {
		format!(
			"entries={} entry_bytes={} objects={} object_bytes={} trees={} tree_bytes={} leases={} lease_bytes={} other={} other_bytes={} total_files={} total_bytes={}",

			self.Entries,

			self.Entry_Bytes,

			self.Objects,

			self.Object_Bytes,

			self.Trees,

			self.Tree_Bytes,

			self.Leases,

			self.Lease_Bytes,

			self.Other,

			self.Other_Bytes,

			self.Total_Files,

			self.Total_Bytes,
		)
	}
}

/// Measure the on-disk usage of one cache root.
pub fn Scan(Root:&Path) -> CacheUsageRow {

	let mut Out = CacheUsageRow::default();

	let Ok(Entries) = std::fs::read_dir(Root) else {
		return Out;
	};

	for Each in Entries.flatten() {
		let Path = Each.path();

		let Ok(Kind) = Each.file_type() else {
			continue;
		};

		if Kind.is_dir() {
			let Name = Each.file_name();

			let Name = Name.to_string_lossy();

			let mut Files = 0u64;

			let mut Bytes = 0u64;

			Walk(&Path, &mut |Length| {
				Files = Files.saturating_add(1);

				Bytes = Bytes.saturating_add(Length);
			});

			match Name.as_ref() {
				"entries" => {
					Out.Entries = Out.Entries.saturating_add(Files);

					Out.Entry_Bytes = Out.Entry_Bytes.saturating_add(Bytes);
				},

				"objects" => {
					Out.Objects = Out.Objects.saturating_add(Files);

					Out.Object_Bytes = Out.Object_Bytes.saturating_add(Bytes);
				},

				"trees" => {
					Out.Trees = Out.Trees.saturating_add(Files);

					Out.Tree_Bytes = Out.Tree_Bytes.saturating_add(Bytes);
				},

				"leases" => {
					Out.Leases = Out.Leases.saturating_add(Files);

					Out.Lease_Bytes = Out.Lease_Bytes.saturating_add(Bytes);
				},

				_ => {
					Out.Other = Out.Other.saturating_add(Files);

					Out.Other_Bytes = Out.Other_Bytes.saturating_add(Bytes);
				},
			}
		} else if Kind.is_file() {
			if let Ok(Meta) = Each.metadata() {
				Out.Other = Out.Other.saturating_add(1);

				Out.Other_Bytes = Out.Other_Bytes.saturating_add(Meta.len());
			}
		}
	}

	Out.Total_Files = Out
		.Entries
		.saturating_add(Out.Objects)
		.saturating_add(Out.Trees)
		.saturating_add(Out.Leases)
		.saturating_add(Out.Other);

	Out.Total_Bytes = Out
		.Entry_Bytes
		.saturating_add(Out.Object_Bytes)
		.saturating_add(Out.Tree_Bytes)
		.saturating_add(Out.Lease_Bytes)
		.saturating_add(Out.Other_Bytes);

	Out
}

/// Count regular files and their bytes below `Directory` without following
/// symlinks.
fn Walk(Directory:&Path, Visit:&mut dyn FnMut(u64)) {

	let Ok(Entries) = std::fs::read_dir(Directory) else {
		return;
	};

	for Each in Entries.flatten() {
		let Ok(Kind) = Each.file_type() else {
			continue;
		};

		if Kind.is_dir() {
			Walk(&Each.path(), Visit);
		} else if Kind.is_file() {
			if let Ok(Meta) = Each.metadata() {
				Visit(Meta.len());
			}
		}
	}
}
