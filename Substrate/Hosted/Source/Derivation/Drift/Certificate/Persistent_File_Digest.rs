//! # Hosted::Derivation::Drift::Certificate::Persistent_File_Digest: content digest of one file through the persistent digest owner

/// Content digest and byte length of one file through the shared
/// `Hosted::Scan::File::Digest_For_Root` engine: the persistent stamp-validated
/// digest owner rooted at the shared scan-cache family directory when the shared
/// cache is enabled, or the process scan cache otherwise.
pub(super) fn Fn(Root: &Path, At: &Path) -> Option<(String, u64)> {
	crate::Scan::File::Digest_For_Root(Root, At).ok()
}

use std::path::Path;

