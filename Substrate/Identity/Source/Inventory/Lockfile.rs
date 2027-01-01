//! # Identity::Inventory::Lockfile: nearest lockfile probe
//!
//! ## Contract
//!
//! - `Fn(<Package>) -> (Option<String>, Vec<String>)`: the nearest lockfile
//!   above the package, and every path probed without one.
//!
//! ## Limits
//!
//! - The absent paths are part of the declaration rather than a second list;
//!   the directive writer does not watch them.

/// The nearest lockfile above the package, and every path probed without one.
///
/// The absent paths are part of the declaration rather than a second list:
/// creating one of them is a change to the resolution, so the identity that
/// stated its absence is no longer the identity of the build. The directive
/// writer does not watch them, because Cargo reruns forever on a declared path
/// that does not exist.
pub(super) fn Fn(Package: &Path) -> (Option<String>, Vec<String>) {
	let mut At = Package.to_path_buf();

	let mut Absent: Vec<String> = Vec::new();

	loop {
		let Lock = At.join("Cargo.lock");

		match Lock.is_file() {
			true => return (Some(super::Slashed::Fn(&Lock)), Absent),

			false => Absent.push(super::Slashed::Fn(&Lock)),
		}

		match At.pop() {
			true => {},

			false => return (None, Absent),
		}
	}
}

use std::path::Path;
