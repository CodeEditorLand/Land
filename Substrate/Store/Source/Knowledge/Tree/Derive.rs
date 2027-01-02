//! # LibraryStore::Knowledge::Tree::Derive: derive one tree row per module area from the source facts already in the store

/// Derive one tree row per module area from the source facts already in the
/// store.
pub fn Fn(Store: &std::path::Path) -> Result<Vec<Type>, String> {
	let mut By_ID: BBTreeMap<String, Acc> = BBTreeMap::new();

	let mut Note = |Module: &str, What: &str| {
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

	// The source tables are independent read-only snapshots; read them
	// concurrently on the shared Hosted Rayon pool (wasm sequential) and feed
	// the deterministic accumulator in the fixed table order below.
	let Readers: [(&'static str, fn(&std::path::Path) -> Vec<String>); 11] = [
		("Service", |Store| {
			S!(crate::Contract::Service::Read(Store) |> Default)
				.into_iter()
				.map(|Each| Each.Module)
				.collect()
		}),
		("Channel", |Store| {
			S!(crate::Contract::Channel::Read(Store) |> Default)
				.into_iter()
				.map(|Each| Each.Module)
				.collect()
		}),
		("Proxy", |Store| {
			S!(crate::Contract::Proxy::Read(Store) |> Default)
				.into_iter()
				.map(|Each| Each.Module)
				.collect()
		}),
		("Schema", |Store| {
			S!(crate::Contract::Schema::Read(Store) |> Default)
				.into_iter()
				.map(|Each| Each.Module)
				.collect()
		}),
		("Command", |Store| {
			S!(crate::Contract::Command::Read(Store) |> Default)
				.into_iter()
				.map(|Each| Each.Module)
				.collect()
		}),
		("Condition", |Store| {
			S!(crate::Contract::Condition::Read(Store) |> Default)
				.into_iter()
				.map(|Each| Each.Module)
				.collect()
		}),
		("Event", |Store| {
			S!(crate::Lifecycle::Event::Read(Store) |> Default)
				.into_iter()
				.map(|Each| Each.Module)
				.collect()
		}),
		("StateFamily", |Store| {
			S!(crate::Lifecycle::StateFamily::Read(Store) |> Default)
				.into_iter()
				.map(|Each| Each.Module)
				.collect()
		}),
		("Keybinding", |Store| {
			S!(crate::Inventory::Keybinding::Read(Store) |> Default)
				.into_iter()
				.map(|Each| Each.Module)
				.collect()
		}),
		("ExtensionPoint", |Store| {
			S!(crate::Interface::ExtensionPoint::Read(Store) |> Default)
				.into_iter()
				.map(|Each| Each.Module)
				.collect()
		}),
		("Menu", |Store| {
			S!(crate::Inventory::Menu::Read(Store) |> Default)
				.into_iter()
				.map(|Each| Each.Module)
				.collect()
		}),
	];

	#[cfg(not(target_family = "wasm"))]
	let Tables: Vec<(&'static str, Vec<String>)> =
		Hosted::Execution::Rayon::Map(&Readers, |(What, Read)| {
			(*What, Read(Store))
		});

	#[cfg(target_family = "wasm")]
	let Tables: Vec<(&'static str, Vec<String>)> =
		Readers.iter().map(|(What, Read)| (*What, Read(Store))).collect();

	for (What, Modules) in Tables {
		for Module in Modules {
			Note(&Module, What);
		}
	}

	let mut Out: Vec<Type> = Vec::new();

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
			Channels: Acc.Channels,
			Commands: Acc.Commands,
			Conditions: Acc.Conditions,
			Element,
			Events: Acc.Events,
			ExtensionPoints: Acc.ExtensionPoints,
			ID,
			Keybindings: Acc.Keybindings,
			Menus: Acc.Menus,
			Prefixes: Acc.Prefixes.into_iter().collect(),
			Proxies: Acc.Proxies,
			Schemas: Acc.Schemas,
			Services: Acc.Services,
			StateFamilies: Acc.StateFamilies,
		});
	}

	Ok(Out)
}

use super::*;
