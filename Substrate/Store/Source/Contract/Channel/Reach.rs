//! # LibraryStore::Contract::Channel::Reach

use super::*;

/// Derive the channel -> service reach: a channel whose handler names a
/// service pairs with that service row; otherwise a channel pairs with every
/// service whose id (six characters or longer) appears in the handler target
/// text, or whose id stem (the id without a trailing `Service`, six characters
/// or longer) equals the channel id, with or without a `Service` suffix.
pub fn Fn(
	Channels:&[Type],

	Services:&[crate::Contract::Service::Type],
) -> Vec<(String, String)> {
	let mut Out:Vec<(String, String)> = Vec::new();

	for One in Channels {
		for Service in Services {
			let Matched = match One.Service.is_empty() {
				true => {
					let Target_Hit = Service.ID.len() >= 6
						&& One.Target.contains(&Service.ID);

					let Stem = Service.ID.strip_suffix("Service").unwrap_or("");

					let Name_Hit = Stem.len() >= 6
						&& (One.ID == Stem
							|| One.ID == format!("{Stem}Service"));

					Target_Hit || Name_Hit
				},

				false => {
					One.Service == Service.ID || One.Service == Service.Symbol
				},
			};

			if !Matched {
				continue;
			}

			let Pair = (
				format!("{}@{}", One.ID, One.Module),
				format!("{}@{}", Service.ID, Service.Module),
			);

			if !Out.contains(&Pair) {
				Out.push(Pair);
			}
		}
	}

	Out.sort();

	Out
}
