//! # Constructive::Requirement::Binary: the workspace binary a build runs, chosen by the profile
//!
//! ## Contract
//!
//! - One resolution rule MUST prefer the profile's target directory (`release`
//!   for release/production, `debug` otherwise), then the other, then `PATH`; a
//!   found target binary MUST be absolute.
//! - A target binary MUST be found under its bare name or with the platform
//!   executable suffix (`EXE_SUFFIX`, e.g. `.exe` on Windows).
//! - A guessed profile or a relative target answer MUST be refused; only the
//!   PATH fallback is a bare name.
//!
//! ## Limits
//!
//! - One rule, one place; no caller-specific order.
//! - Child processes with their own working directory can run the result.

/// Resolve one workspace binary under `Root` for a release or debug build.
pub fn Fn(Name:&str, Root:&Path, Release:bool) -> String {

	let Order:[&str; 2] = match Release {
		true => ["release", "debug"],

		false => ["debug", "release"],
	};

	// Probe the bare name first (POSIX builds, or a caller that already spells
	// the suffix), then the platform executable suffix so `Rest` finds
	// `Rest.exe` on Windows. The suffix is empty outside Windows.
	let mut Names:Vec<String> = vec![Name.to_string()];

	let Suffix = std::env::consts::EXE_SUFFIX;

	if !Suffix.is_empty() && !Name.ends_with(Suffix) {
		Names.push(format!("{Name}{Suffix}"));
	}

	for Kind in Order {
		for Each in &Names {
			let Candidate = Root.join("Target").join(Kind).join(Each);

			if Candidate.is_file() {
				return B!(Candidate |> Lossy);
			}
		}
	}

	Name.to_string()
}

use std::path::Path;
