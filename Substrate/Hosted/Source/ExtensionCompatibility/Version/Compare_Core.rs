//! # Hosted::ExtensionCompatibility::Version::Compare_Core: compare the dot-separated numeric core of two versions

/// Compare the dot-separated numeric core of two versions.
pub(super) fn Fn(Left: &str, Right: &str) -> Ordering {
	let mut LeftParts = Left.split('.');

	let mut RightParts = Right.split('.');

	loop {
		match (LeftParts.next(), RightParts.next()) {
			(None, None) => return Ordering::Equal,

			(None, Some(_)) => return Ordering::Less,

			(Some(_), None) => return Ordering::Greater,

			(Some(Left), Some(Right)) => {
				let Compared = match (Left.parse::<u64>(), Right.parse::<u64>())
				{
					(Ok(Left), Ok(Right)) => Left.cmp(&Right),

					_ => Left.cmp(Right),
				};

				if Compared != Ordering::Equal {
					return Compared;
				}
			},
		}
	}
}

use std::cmp::Ordering;
