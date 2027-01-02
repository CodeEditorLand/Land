//! # LibraryStore::Foundation::Snapshot::Emit_Load: load the emitter rows from one open of the store: the build scripts read these tables together, so one read transaction replaces the six

/// Load the emitter rows from one open of the store: the build scripts read
/// these tables together, so one read transaction replaces the six separate
/// opens the emitters used to make.
pub fn Fn(Store: &Path) -> Result<Emit::SnapshotEmit, String> {
	Emit_Load_Optional::Fn(Store)?.ok_or_else(|| {
		String::from(
			"no `Active` selection row: run `Store select <store> \
			 <composition>`",
		)
	})
}

use super::*;
