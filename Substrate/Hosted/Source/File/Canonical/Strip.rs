//! # Hosted::File::Reads::Canonical::Strip: strip the verbatim disk prefix
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> Option<String>`: the path without its `\\?\` prefix, when
//!   the remainder names the same file in the regular Windows form.
//!
//! ## Limits
//!
//! - Windows only.

/// The path without its `\\?\` prefix, when the remainder names the same file
/// in the regular Windows form.
pub(super) fn Fn(At: &Path) -> Option<String> {
	let mut Parts = At.components();

	match Parts.next() {
		Some(Component::Prefix(Kind))
			if matches!(Kind.kind(), Prefix::VerbatimDisk(..)) => {},

		_ => return None,
	}

	for Each in Parts {
		match Each {
			Component::RootDir => {},

			Component::Normal(Name) => {
				if !super::Valid::Fn(Name) || super::Reserved::Fn(Name) {
					return None;
				}
			},

			_ => return None,
		}
	}

	if At.as_os_str().len() > 260 && super::Wide::Fn(At.as_os_str()) > 260 {
		return None;
	}

	use std::path::{Component, Prefix};

	At.to_str()?.get(4..).map(|Each| Each.to_string())
}

use std::path::Path;
