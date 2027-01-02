//! # Hosted::Derivation::Drift::Certificate::Persistent_File_Digest: content digest of one file through the persistent digest owner

/// Content digest and byte length of one file through the persistent
/// stamp-validated file-digest owner when the shared cache is enabled, or the
/// process scan cache otherwise.
pub(super) fn Fn(Root: &Path, At: &Path) -> Option<(String, u64)> {
	if crate::Cache::Enabled::Fn() {
		let Policy = crate::Derivation::Incremental::Policy::With_Root(
			crate::Cache::Layout::Resolve(
				Root,
				crate::Cache::Layout::Kind::Scan,
			),
		);

		crate::Derivation::Incremental::File_Digest_With(&Policy, At).ok()
	} else {
		crate::Scan::File::Digest(At).ok()
	}
}

use std::path::Path;
