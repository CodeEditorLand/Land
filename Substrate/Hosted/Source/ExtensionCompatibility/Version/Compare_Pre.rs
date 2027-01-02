//! # Hosted::ExtensionCompatibility::Version::Compare_Pre: compare prerelease suffixes (numeric identifiers below non-numeric ones)

/// Compare prerelease suffixes (numeric identifiers below non-numeric ones).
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

					(Ok(_), Err(_)) => Ordering::Less,

					(Err(_), Ok(_)) => Ordering::Greater,

					(Err(_), Err(_)) => Left.cmp(Right),
				};

				if Compared != Ordering::Equal {
					return Compared;
				}
			},
		}
	}
}

use std::cmp::Ordering;
