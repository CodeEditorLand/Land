//! # LibraryStore::Runtime::Publish::Hash_All

/// Hash every file concurrently, returning `(relative path, hex digest)` in
/// input order.
///
/// The pool is rayon's work-stealing pool: the cost is blocked reads, so the
/// threads are bounded to the machine's parallelism rather than to a chunk
/// count, and a slow file on one worker is stolen around by the others.
pub(super) fn Fn(
	Root:&Path,

	Files:&[std::path::PathBuf],
) -> Result<Vec<(String, String)>, String> {

	if Files.is_empty() {
		return Ok(Vec::new());
	}

	// Every file is one read and one hash, so the work runs on rayon's
	// work-stealing pool. The results are collected in input order and the
	// first failure in that order is the one reported, so a parallel digest
	// names the same file a sequential one would.
	let Done:Vec<Result<(String, String), String>> = Files
		.par_iter()
		.map(|Each:&std::path::PathBuf| -> Result<(String, String), String> {
			let Bytes = std::fs::read(Each)
				.map_err(|Problem| format!("{}: {Problem}", Each.display()))?;

			// The *relative path*, not the file name: two files sharing a
			// name in different directories must not collapse, or the digest
			// stops being a function of the tree's shape.
			let Relative = Spatial::Path::Relative_Or::Fn(Root, Each);

			Ok((Relative, Kernel::Identity::DigestBytes::Fn(&Bytes)))
		})
		.collect();

	let mut Out:Vec<(String, String)> = Vec::with_capacity(Files.len());

	for Each in Done {
		Out.push(Each?);
	}

	Ok(Out)
}

use super::*;
