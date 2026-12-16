//! # Store::Tree: the source tree a capability owns
//!
//! ## What this is
//!
//! `Tree` rows: `{ Id, Prefixes, Element, Services, Channels, Proxies, Schemas,
//! Commands, Conditions, Events, StateFamilies, Keybindings, ExtensionPoints,
//! Menus }` - one row per VSCode source area, derived by grouping the `Module`
//! column of the source facts on the path convention. A tree is the unit a
//! capability owns: its prefixes, the Element that provides it, and how many
//! fact rows each kind contributed.
//!
//! Declared through `Family!` (`Projection: "trees"`).
//!
//! ## Why it exists
//!
//! The capability set was hand-picked; the source already says which modules
//! form one feature. Grouping the facts by their module prefix derives the
//! ownership edge (`Tree` -> `Capability` -> `Subscription` -> `Rail` ->
//! `Manifest`) from what Rest already recorded.
//!
//! ## What it refuses
//!
//! - A tree without an id or a prefix: refused at write.

use std::collections::{BTreeMap, BTreeSet};

crate::Family! {

	Tree,

	Schema: "Land.Knowledge.Tree/dev",

	Table: Tree,

	Title: "Trees",

	Projection: "trees",

	Fields {
		Id: String,

		Prefixes: Vec<String>,

		Element: String,

		Services: u64,

		Channels: u64,

		Proxies: u64,

		Schemas: u64,

		Commands: u64,

		Conditions: u64,

		Events: u64,

		StateFamilies: u64,

		Keybindings: u64,

		ExtensionPoints: u64,

		Menus: u64,
	},

	Key: |Each: &Type| Each.Id.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Id.is_empty() || Each.Prefixes.is_empty() {
			return Err(String::from("a tree needs an id and a prefix"));
		}

		Ok(())
	},

	Message: "every tree names its id, prefixes, element and fact counts",
}

/// The tree one source module belongs to: `(Id, Prefix, Element)`.
///
/// The convention is VSCode's own layout: `vs/workbench/contrib/<x>`,
/// `vs/workbench/services/<x>`, `vs/platform/<x>`, `vs/workbench/api`,
/// `vs/base/<x>`, `vs/editor/<x>`, `vs/code`, `vs/sessions`. A `<x>Contrib`
/// segment folds into `<x>` so one feature's contributions share a tree.
pub fn Of(Module:&str) -> Option<(String, String, String)> {
	let Parts:Vec<&str> = Module.split('/').collect();

	if Parts.len() < 3 || Parts[0] != "vs" {
		return None;
	}

	let Found = match Parts[1] {
		"workbench" => {
			if Parts.len() >= 4 && Parts[2] == "contrib" {
				let Raw = Parts[3];

				let Id = Raw.trim_end_matches("Contrib").to_string();

				Some((
					Id,
					format!("vs/workbench/contrib/{Raw}"),
					String::from("Sky"),
				))
			} else if Parts.len() >= 4 && Parts[2] == "services" {
				Some((
					Parts[3].to_string(),
					format!("vs/workbench/services/{}", Parts[3]),
					String::from("Sky"),
				))
			} else if Parts[2] == "api" {
				Some((
					String::from("api"),
					String::from("vs/workbench/api"),
					String::from("Cocoon"),
				))
			} else {
				None
			}
		},

		"platform" => {
			if Parts.len() >= 3 {
				Some((
					Parts[2].to_string(),
					format!("vs/platform/{}", Parts[2]),
					String::from("Wind"),
				))
			} else {
				None
			}
		},

		"base" => {
			if Parts.len() >= 3 {
				Some((
					format!("base-{}", Parts[2]),
					format!("vs/base/{}", Parts[2]),
					String::from("Unknown"),
				))
			} else {
				None
			}
		},

		"editor" => {
			if Parts.len() >= 3 {
				Some((
					format!("editor-{}", Parts[2]),
					format!("vs/editor/{}", Parts[2]),
					String::from("Unknown"),
				))
			} else {
				None
			}
		},

		"code" => {
			Some((
				String::from("code"),
				String::from("vs/code"),
				String::from("Mountain"),
			))
		},

		"sessions" => {
			Some((
				String::from("sessions"),
				String::from("vs/sessions"),
				String::from("Sky"),
			))
		},

		_ => None,
	};

	Found.filter(|(Id, Prefix, _)| !Id.is_empty() && !Prefix.ends_with('/'))
}

struct Acc {
	Prefixes:BTreeSet<String>,

	Elements:BTreeMap<String, u64>,

	Services:u64,

	Channels:u64,

	Proxies:u64,

	Schemas:u64,

	Commands:u64,

	Conditions:u64,

	Events:u64,

	StateFamilies:u64,

	Keybindings:u64,

	ExtensionPoints:u64,

	Menus:u64,
}

impl Acc {
	fn New() -> Self {
		Acc {
			Prefixes:BTreeSet::new(),

			Elements:BTreeMap::new(),

			Services:0,

			Channels:0,

			Proxies:0,

			Schemas:0,

			Commands:0,

			Conditions:0,

			Events:0,

			StateFamilies:0,

			Keybindings:0,

			ExtensionPoints:0,

			Menus:0,
		}
	}
}

/// Derive one tree row per module area from the source facts already in the
/// store.
pub fn Derive(Store:&std::path::Path) -> Result<Vec<Type>, String> {
	let mut By_ID:BTreeMap<String, Acc> = BTreeMap::new();

	let mut Note = |Module:&str, What:&str| {
		if let Some((Id, Prefix, Element)) = Of(Module) {
			let Entry = By_ID.entry(Id).or_insert_with(Acc::New);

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

	for Each in crate::Service::Read(Store).unwrap_or_default() {
		Note(&Each.Module, "Service");
	}

	for Each in crate::Channel::Read(Store).unwrap_or_default() {
		Note(&Each.Module, "Channel");
	}

	for Each in crate::Proxy::Read(Store).unwrap_or_default() {
		Note(&Each.Module, "Proxy");
	}

	for Each in crate::Schema::Read(Store).unwrap_or_default() {
		Note(&Each.Module, "Schema");
	}

	for Each in crate::Command::Read(Store).unwrap_or_default() {
		Note(&Each.Module, "Command");
	}

	for Each in crate::Condition::Read(Store).unwrap_or_default() {
		Note(&Each.Module, "Condition");
	}

	for Each in crate::Event::Read(Store).unwrap_or_default() {
		Note(&Each.Module, "Event");
	}

	for Each in crate::StateFamily::Read(Store).unwrap_or_default() {
		Note(&Each.Module, "StateFamily");
	}

	for Each in crate::Keybinding::Read(Store).unwrap_or_default() {
		Note(&Each.Module, "Keybinding");
	}

	for Each in crate::ExtensionPoint::Read(Store).unwrap_or_default() {
		Note(&Each.Module, "ExtensionPoint");
	}

	for Each in crate::Menu::Read(Store).unwrap_or_default() {
		Note(&Each.Module, "Menu");
	}

	let mut Out:Vec<Type> = Vec::new();

	for (Id, Acc) in By_ID {
		let mut Element = String::from("Unknown");

		let mut Best = 0u64;

		for (Name, Count) in &Acc.Elements {
			if *Count > Best {
				Best = *Count;

				Element = Name.clone();
			}
		}

		Out.push(Type {
			Id,
			Prefixes:Acc.Prefixes.into_iter().collect(),
			Element,
			Services:Acc.Services,
			Channels:Acc.Channels,
			Proxies:Acc.Proxies,
			Schemas:Acc.Schemas,
			Commands:Acc.Commands,
			Conditions:Acc.Conditions,
			Events:Acc.Events,
			StateFamilies:Acc.StateFamilies,
			Keybindings:Acc.Keybindings,
			ExtensionPoints:Acc.ExtensionPoints,
			Menus:Acc.Menus,
		});
	}

	Ok(Out)
}
