//! # Build::Binary: the workspace binary a build runs, chosen by the profile
//!
//! ## What this is
//!
//! One resolution rule for a helper binary (`Rest`, `Maintain`, `store`): the
//! profile decides which target directory is preferred (`release` for a release
//! or production profile, `debug` otherwise), then the other target directory,
//! then `PATH`. The result is an absolute path when a target binary exists, so
//! a child process started with its own working directory can run it.
//!
//! ## Why it exists
//!
//! Two callers resolved the same binaries differently and unsafely: `Rest()`
//! preferred `Target/debug/Rest` then `Target/release/Rest` and returned a
//! relative path; `Binary()` preferred `./Target/release/Maintain` then
//! `./Target/debug/Maintain`. A release build could run a debug producer, a
//! debug build a release producer, and a relative path resolved against the
//! child's working directory (`Element/Rest`) named a binary that does not
//! exist. One rule, one place.
//!
//! ## What it refuses
//!
//! - A guessed profile: the caller states whether the build is a release build.
//! - A relative answer: a target binary is returned with the root it was found
//!   under; only the PATH fallback is a bare name.

use std::path::Path;

/// Resolve one workspace binary under `Root` for a release or debug build.
pub fn Fn(Name:&str, Root:&Path, Release:bool) -> String {
	let Order:[&str; 2] = match Release {
		true => ["release", "debug"],

		false => ["debug", "release"],
	};

	for Kind in Order {
		let Candidate = Root.join("Target").join(Kind).join(Name);

		if Candidate.is_file() {
			return Candidate.to_string_lossy().to_string();
		}
	}

	Name.to_string()
}
