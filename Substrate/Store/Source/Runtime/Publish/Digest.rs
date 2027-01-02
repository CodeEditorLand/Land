//! # LibraryStore::Runtime::Publish::Digest: the digest of everything at one address: a file, or a tree
//!
//! ## Contract
//!
//! - **A file** is `SHA-256(contents)`.
//! - **A tree** is `SHA-256` over its entries in sorted relative-path order,
//!   each entry contributing `path || 0x00 || hex(SHA-256(contents)) || 0x00`.
//! - That is a Merkle fold: per-file digests composed in path order. Two
//!   properties follow and both are required - the same tree hashes the same
//!   **wherever it sits** (paths are relative), and the fold is
//!   order-independent of any parallelism (the sort happens before the fold).
//! - The tree walk is **parallel** because it is I/O bound: measured
//!   2026-12-15, hashing ~9,000 files serially took 2:11 at 2 % CPU - the work
//!   was waiting on reads. Each file is hashed on its own thread and the
//!   results are folded **in sorted order**, so the digest stays a function of
//!   the bytes rather than of the schedule.
//!
//! ## Limits
//!
//! - Breaking change, recorded deliberately: the first implementation folded
//!   the file **bytes** directly instead of their digests. Same tree, different
//!   digest (`0a7a1cd7...` vs `1fb1b9c8...`). The Merkle form was adopted
//!   because it is parallelisable and composable - a subtree can be hashed once
//!   and reused - but a record written by the byte-fold is **not comparable**
//!   with one written here.
//! - Two implementations of "the tree's identity" is precisely the defect this
//!   crate exists to remove, so the definition lives in this comment and
//!   nowhere else.
//! - An absent artefact: refused with `artefact absent: <path>` when the
//!   address is neither a file nor a directory.

/// Digest the file or directory at `At`; the definition is the module contract
/// above.
pub fn Fn(At: &Path) -> Result<String, String> {
	if At.is_file() {
		let (SHA256, _) =
			S!(Context(Hosted::Digest::Stream::Read(At), At.display()))?;

		return Ok(SHA256);
	}

	S!(Guard(At.is_dir(), format!("artefact absent: `{}`", At.display())));

	let Files = Hosted::Walk::FilesAnyResult::Fn(At, &[])?;

	// One digest per file, computed concurrently.
	let Hashed = Hash_All::Fn(At, &Files)?;

	// Fold in path order: the same tree hashes the same however the threads
	// ran.
	let mut Hasher = Hosted::Digest::Stream::DigestStream::New();

	for (Relative, File_Digest) in Hashed {
		Hasher.Update(Relative.as_bytes());

		Hasher.Update(&[0u8]);

		Hasher.Update(File_Digest.as_bytes());

		Hasher.Update(&[0u8]);
	}

	Ok(Hasher.Finish())
}

use super::*;
