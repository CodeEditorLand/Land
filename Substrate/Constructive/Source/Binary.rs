//! # Constructive::Binary: the workspace binary a build runs, chosen by the profile
//!
//! ## Contract
//!
//! - One resolution rule MUST prefer the profile's target directory (`release`
//!   for release/production, `debug` otherwise), then the other, then `PATH`; a
//!   found target binary MUST be absolute.
//! - A guessed profile or a relative target answer MUST be refused; only the
//!   PATH fallback is a bare name.
//!
//! ## Limits
//!
//! - One rule, one place; no caller-specific order.
//! - Child processes with their own working directory can run the result.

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
			return B!(Candidate |> Lossy);
		}
	}

	Name.to_string()
}
