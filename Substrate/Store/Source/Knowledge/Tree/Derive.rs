//! # LibraryStore::Knowledge::Tree::Derive

/// Derive one tree row per module area from the source facts already in the
/// store.
pub fn Fn(Store:&std::path::Path) -> Result<Vec<Type>, String> {

	let mut By_ID:BBTreeMap<String, Acc> = BBTreeMap::new();

	let mut Note = |Module:&str, What:&str| {
		if let Some((ID, Prefix, Element)) = Of::Fn(Module) {
			let Entry = By_ID.entry(ID).or_insert_with(Acc::New);

			Entry.Prefixes.insert(Prefix);

			*Entry.Elements.entry(Element).or_insert(0) += 1;

			match What {
				"Service" => Entry.Services += 1,

				"Channel" => Entry.Channels += 1,

				"Proxy" => Entry.Proxies += 1,

				"Schema" => Entry.Schemas += 1,

				"Command" => Entry.Commands += 1,

				"Condition" => Entry.Conditions += 1,

				"Event" => Entry.Events += 1,

				"StateFamily" => Entry.StateFamilies += 1,

				"Keybinding" => Entry.Keybindings += 1,

				"ExtensionPoint" => Entry.ExtensionPoints += 1,

				"Menu" => Entry.Menus += 1,

				_ => {},
			}
		}
	};

	for Each in S!(crate::Contract::Service::Read(Store) |> Default) {
		Note(&Each.Module, "Service");
	}

	for Each in S!(crate::Contract::Channel::Read(Store) |> Default) {
		Note(&Each.Module, "Channel");
	}

	for Each in S!(crate::Contract::Proxy::Read(Store) |> Default) {
		Note(&Each.Module, "Proxy");
	}

	for Each in S!(crate::Contract::Schema::Read(Store) |> Default) {
		Note(&Each.Module, "Schema");
	}

	for Each in S!(crate::Contract::Command::Read(Store) |> Default) {
		Note(&Each.Module, "Command");
	}

	for Each in S!(crate::Contract::Condition::Read(Store) |> Default) {
		Note(&Each.Module, "Condition");
	}

	for Each in S!(crate::Lifecycle::Event::Read(Store) |> Default) {
		Note(&Each.Module, "Event");
	}

	for Each in S!(crate::Lifecycle::StateFamily::Read(Store) |> Default) {
		Note(&Each.Module, "StateFamily");
	}

	for Each in S!(crate::Inventory::Keybinding::Read(Store) |> Default) {
		Note(&Each.Module, "Keybinding");
	}

	for Each in S!(crate::Interface::ExtensionPoint::Read(Store) |> Default) {
		Note(&Each.Module, "ExtensionPoint");
	}

	for Each in S!(crate::Inventory::Menu::Read(Store) |> Default) {
		Note(&Each.Module, "Menu");
	}

	let mut Out:Vec<Type> = Vec::new();

	for (ID, Acc) in By_ID {
		let mut Element = String::from("Unknown");

		let mut Best = 0u64;

		for (Name, Count) in &Acc.Elements {
			if *Count > Best {
				Best = *Count;

				Element = Name.clone();
			}
		}

		Out.push(Type {
			Channels:Acc.Channels,
			Commands:Acc.Commands,
			Conditions:Acc.Conditions,
			Element,
			Events:Acc.Events,
			ExtensionPoints:Acc.ExtensionPoints,
			ID,
			Keybindings:Acc.Keybindings,
			Menus:Acc.Menus,
			Prefixes:Acc.Prefixes.into_iter().collect(),
			Proxies:Acc.Proxies,
			Schemas:Acc.Schemas,
			Services:Acc.Services,
			StateFamilies:Acc.StateFamilies,
		});
	}

	Ok(Out)
}

use super::*;
