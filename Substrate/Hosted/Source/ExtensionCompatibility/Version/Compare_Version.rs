//! # Hosted::ExtensionCompatibility::Version::Compare_Version: compare two registry version strings in semver order

/// Compare two registry version strings in semver order (prerelease below the
/// matching release, numeric segments numerically, non-numeric lexically).
pub fn Fn(Left: &str, Right: &str) -> Ordering {
	let (Left_Core, Left_Pre) = match Left.split_once('-') {
		Some((Core, Pre)) => (Core, Some(Pre)),

		None => (Left, None),
	};

	let (Right_Core, Right_Pre) = match Right.split_once('-') {
		Some((Core, Pre)) => (Core, Some(Pre)),

		None => (Right, None),
	};

	let Core = Compare_Core(Left_Core, Right_Core);

	if Core != Ordering::Equal {
		return Core;
	}

	match (Left_Pre, Right_Pre) {
		(None, None) => Ordering::Equal,

		(None, Some(_)) => Ordering::Greater,

		(Some(_), None) => Ordering::Less,

		(Some(Left), Some(Right)) => Compare_Pre(Left, Right),
	}
}

use std::cmp::Ordering;

use super::Compare_Core::Fn as Compare_Core;
use super::Compare_Pre::Fn as Compare_Pre;
