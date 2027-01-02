//! # Hosted::ExtensionCompatibility::Range::Version_Order: order two installed version strings for placement candidate selection

/// Order two installed version strings for placement candidate selection.
pub fn Fn(A: &str, B: &str) -> Ordering {
	let Key = |Text: &str| -> Option<(u64, u64, u64, Option<String>)> {
		let Text = Text.trim().trim_start_matches(['v', '=']);

		let Text = Text.split('+').next()?;

		let (Core, Pre) = match Text.split_once('-') {
			Some((Core, Pre)) => (Core, Some(Pre.to_string())),

			None => (Text, None),
		};

		let mut Parts = Core.split('.');

		let Major: u64 = Parts.next()?.parse().ok()?;

		let Minor: u64 = match Parts.next() {
			Some(Each) => Each.parse().ok()?,

			None => 0,
		};

		let Patch: u64 = match Parts.next() {
			Some(Each) => Each.parse().ok()?,

			None => 0,
		};

		if Parts.next().is_some() {
			return None;
		}

		Some((Major, Minor, Patch, Pre))
	};

	let (Some(AKey), Some(BKey)) = (Key(A), Key(B)) else {
		return A.cmp(B);
	};

	match (AKey.0, AKey.1, AKey.2).cmp(&(BKey.0, BKey.1, BKey.2)) {
		Ordering::Equal => {},

		Other => return Other,
	}

	match (&AKey.3, &BKey.3) {
		(None, None) => Ordering::Equal,

		(None, Some(_)) => Ordering::Greater,

		(Some(_), None) => Ordering::Less,

		(Some(APre), Some(BPre)) => {
			let mut Ait = APre.split('.');

			let mut Bit = BPre.split('.');

			loop {
				match (Ait.next(), Bit.next()) {
					(None, None) => return Ordering::Equal,

					(None, Some(_)) => return Ordering::Less,

					(Some(_), None) => return Ordering::Greater,

					(Some(APart), Some(BPart)) => {
						let Order = match (
							APart.parse::<u64>(),
							BPart.parse::<u64>(),
						) {
							(Ok(APart), Ok(BPart)) => APart.cmp(&BPart),

							_ => APart.cmp(BPart),
						};

						if Order != Ordering::Equal {
							return Order;
						}
					},
				}
			}
		},
	}
}

use std::cmp::Ordering;
