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
pub fn Fn(Name: &str, Root: &Path, Release: bool) -> String {
	let Order: [&str; 2] = match Release {
		true => ["release", "debug"],

		false => ["debug", "release"],
	};

	// Probe the bare name first (POSIX builds, or a caller that already spells
	// the suffix), then the platform executable suffix so `Rest` finds
	// `Rest.exe` on Windows. The suffix is empty outside Windows.
	let mut Names: Vec<String> = vec![Name.to_string()];

	let Suffix = std::env::consts::EXE_SUFFIX;

	if !Suffix.is_empty() && !Name.ends_with(Suffix) {
		Names.push(format!("{Name}{Suffix}"));
	}

	for Kind in Order {
		for Each in &Names {
			let Candidate = Root.join("Target").join(Kind).join(Each);

			if !Candidate.is_file() {
				continue;
			}

			// A found target binary MUST be absolute even when the caller's
			// `Root` is relative; a candidate that cannot be made absolute is
			// refused and the PATH fallback applies.
			match std::path::absolute(&Candidate) {
				Ok(Absolute) if Absolute.is_absolute() => {
					return B!(Absolute |> Lossy);
				},

				_ => continue,
			}
		}
	}

	Name.to_string()
}

use std::path::Path;

#[cfg(test)]
mod Tests {
	use super::*;

	/// A scratch workspace root under the current directory so the test can
	/// pass a relative `Root`; removed on drop.
	struct Fixture {
		Root: std::path::PathBuf,
	}

	impl Fixture {
		/// Create the scratch root with a `Target/debug` directory.
		fn New(Name: &str) -> Self {
			let CWD = std::env::current_dir().expect("current dir");

			let Root = CWD.join("Target").join(format!(
				"constructive-binary-unit-{}-{Name}",
				std::process::id()
			));

			let _ = std::fs::remove_dir_all(&Root);

			std::fs::create_dir_all(Root.join("Target").join("debug"))
				.expect("fixture root");

			Self { Root }
		}

		/// The root spelled relative to the current directory.
		fn Relative(&self) -> std::path::PathBuf {
			let CWD = std::env::current_dir().expect("current dir");

			self.Root.strip_prefix(&CWD).expect("under cwd").to_path_buf()
		}
	}

	impl Drop for Fixture {
		fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.Root); }
	}

	/// A binary found under a relative root is still returned as an absolute
	/// path.
	#[test]
	fn Resolve_Found_Binary_Under_Relative_Root_To_Absolute_Path() {
		let Fixture = Fixture::New("relative");

		let Name = format!("Rest{}", std::env::consts::EXE_SUFFIX);

		let At = Fixture.Root.join("Target").join("debug").join(&Name);

		std::fs::write(&At, b"placeholder").expect("write binary");

		let Found = Fn("Rest", &Fixture.Relative(), false);

		assert!(
			Path::new(&Found).is_absolute(),
			"a found binary must be absolute even for a relative root: {Found}"
		);

		assert_eq!(
			std::path::absolute(&At).expect("absolute"),
			std::path::PathBuf::from(&Found)
		);

		assert_eq!(Fn("Rest", &Fixture.Relative(), false), Found);
	}

	/// No binary under a relative root keeps the bare-name PATH fallback.
	#[test]
	fn Fall_Back_To_Bare_Name_When_Binary_Missing() {
		assert_eq!(
			"Rest",
			Fn("Rest", &Fixture::New("missing").Relative(), false)
		);
	}

	/// The requested profile wins when both target directories hold the
	/// binary; the other profile is the fallback.
	#[test]
	fn Prefer_Requested_Profile_Target_Then_Other_Profile() {
		let Fixture = Fixture::New("profile");

		let Name = format!("Rest{}", std::env::consts::EXE_SUFFIX);

		let Debug_At = Fixture.Root.join("Target").join("debug").join(&Name);

		let Release_At =
			Fixture.Root.join("Target").join("release").join(&Name);

		std::fs::create_dir_all(Release_At.parent().expect("release dir"))
			.expect("release dir");

		std::fs::write(&Debug_At, b"debug").expect("write debug");

		std::fs::write(&Release_At, b"release").expect("write release");

		let Debug = Fn("Rest", &Fixture.Relative(), false);

		let Release = Fn("Rest", &Fixture.Relative(), true);

		assert_eq!(
			std::path::PathBuf::from(Debug),
			std::path::absolute(&Debug_At).expect("absolute debug")
		);

		assert_eq!(
			std::path::PathBuf::from(Release),
			std::path::absolute(&Release_At).expect("absolute release")
		);
	}
}
