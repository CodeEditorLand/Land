//! # LibraryStore::Flow::Reducer::Run::Seal::Freeze_Run: run the freeze pipeline and record the reduction
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<String, String>`: runs `Freeze::Derive`,
//!   `Lock::Write` and `Lock::Verify` in one transaction, reads the locks,
//!   digests `ID|Count|Digest` and appends the `Freeze::Run` reduction.
//!
//! ## Limits
//!
//! - The lock is sealed against the freezes this run derived; a failed verify
//!   rolls every stage back.

/// Run the freeze pipeline and record the reduction.
pub fn Fn(Store:&Path) -> Result<String, String> {
	// One transaction for the whole pipeline: the lock is sealed
	// against the freezes this run derived (nested `Txn` joins the
	// active transaction), and a failed verify rolls every stage
	// back.
	let Steps =
		crate::Foundation::Family::Txn::Fn(Store, || -> Result<Vec<String>, String> {
			let mut Out:Vec<String> = Vec::new();

			for ID in ["Freeze::Derive", "Lock::Write", "Lock::Verify"] {
				Out.push(crate::Flow::Reducer::Run(Store, ID)?);
			}

			Ok(Out)
		})?;

	let Locks = crate::Build::Lock::Read(Store)?;

	let Digest = Projective::File::Digest_Of::Fn(
		&Locks
			.iter()
			.map(|Each| format!("{}|{}|{}", Each.ID, Each.Count, Each.Digest))
			.collect::<Vec<_>>()
			.join(";"),
	);

	let Seq = crate::Flow::Reduction::Append::Fn(Store, "Freeze::Run", &Digest, &[])?;

	Ok(format!(
		"reduce Freeze::Run -> {} lock(s), reduction {:?}: {}",
		Locks.len(),
		Seq,
		Steps.join("; ")
	))
}

use std::path::Path;
