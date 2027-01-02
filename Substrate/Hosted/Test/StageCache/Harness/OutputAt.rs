//! # Hosted::Test::StageCache::Harness::OutputAt: recorded output row for a path
//! and digest
//!
//! ## Contract
//!
//! - `Fn(At, Digest) -> Output`: one recorded output row at the lossy path form
//!   of `At` with the given digest.

/// One recorded output row at the lossy path form of `At` with the given
/// digest.
pub fn Fn(At: &Path, Digest: &str) -> Output {
	Output { At: At.to_string_lossy().into_owned(), Digest: Digest.to_string() }
}

use std::path::Path;

use Hosted::Stage::Cache::Output;
