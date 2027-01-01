//! # LibraryStore::Knowledge::Tree: the source tree a capability owns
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

Family! {

	Tree,

	Schema: "Land.Knowledge.Tree/dev",

	Table: Tabular::Storage::Table::Contract::Capability::Tree::Const,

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

#[path = "Tree/New.rs"]
pub mod New;

#[path = "Tree/Of.rs"]
pub mod Of;

#[path = "Tree/Derive.rs"]
pub mod Derive;

struct Acc {
	Prefixes: BBTreeSet<String>,

	Elements: BBTreeMap<String, u64>,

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
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};
