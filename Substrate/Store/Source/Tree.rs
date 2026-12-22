//! # LibraryStore::Tree: the source tree a capability owns
//!
//! ## Contract
//!
//! - `Tree` rows MUST record one VSCode source area derived by grouping
//!   source-fact modules on path convention: prefixes, providing Element and
//!   counts per fact kind.
//! - Rows MUST be declared through `Family!` (`Projection: "trees"`); a tree
//!   without id or prefix MUST be refused at write.
//!
//! ## Limits
//!
//! - The source says which modules form one feature; no hand-picked capability
//!   set.
//! - Derives the ownership edge `Tree -> Capability -> Subscription -> Rail ->
//!   Manifest`.

use bbtree::unsync::{BBTreeMap, BBTreeSet};

Family! {

	Tree,

	Schema: "Land.Knowledge.Tree/dev",

	Table: Tree,

	Title: "Trees",

	Projection: "trees",

	Field {
		ID: String,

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

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty() || Each.Prefixes.is_empty() {
			return Err(String::from("a tree needs an id and a prefix"));
		}

		Ok(())
	},

	Message: "every tree names its id, prefixes, element and fact counts",
}

/// The tree one source module belongs to: `(ID, Prefix, Element)`.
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

				let ID = Raw.trim_end_matches("Contrib").to_string();

				Some((
					ID,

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

					String::from("Rest"),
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

	Found.filter(|(ID, Prefix, _)| !ID.is_empty() && !Prefix.ends_with('/'))
}

struct Acc {

	Prefixes:BBTreeSet<String>,

	Elements:BBTreeMap<String, u64>,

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
			Channels:0,

			Commands:0,

			Conditions:0,

			Elements:BBTreeMap::new(),

			Events:0,

			ExtensionPoints:0,

			Keybindings:0,

			Menus:0,

			Prefixes:BBTreeSet::new(),

			Proxies:0,

			Schemas:0,

			Services:0,

			StateFamilies:0,
		}
	}
}

/// Derive one tree row per module area from the source facts already in the
/// store.
pub fn Derive(Store:&std::path::Path) -> Result<Vec<Type>, String> {

	let mut By_ID:BBTreeMap<String, Acc> = BBTreeMap::new();

	let mut Note = |Module:&str, What:&str| {
		if let Some((ID, Prefix, Element)) = Of(Module) {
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

	for Each in S!(crate::Service::Read(Store) |> Default) {
		Note(&Each.Module, "Service");
	}

	for Each in S!(crate::Channel::Read(Store) |> Default) {
		Note(&Each.Module, "Channel");
	}

	for Each in S!(crate::Proxy::Read(Store) |> Default) {
		Note(&Each.Module, "Proxy");
	}

	for Each in S!(crate::Schema::Read(Store) |> Default) {
		Note(&Each.Module, "Schema");
	}

	for Each in S!(crate::Command::Read(Store) |> Default) {
		Note(&Each.Module, "Command");
	}

	for Each in S!(crate::Condition::Read(Store) |> Default) {
		Note(&Each.Module, "Condition");
	}

	for Each in S!(crate::Event::Read(Store) |> Default) {
		Note(&Each.Module, "Event");
	}

	for Each in S!(crate::StateFamily::Read(Store) |> Default) {
		Note(&Each.Module, "StateFamily");
	}

	for Each in S!(crate::Keybinding::Read(Store) |> Default) {
		Note(&Each.Module, "Keybinding");
	}

	for Each in S!(crate::ExtensionPoint::Read(Store) |> Default) {
		Note(&Each.Module, "ExtensionPoint");
	}

	for Each in S!(crate::Menu::Read(Store) |> Default) {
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
