//! # LibraryStore::Build::Projector::Render: route a recipe to its render leaf
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Element>, <Recipe>) -> Result<String, String>`: renders one
//!   projection by recipe, routing each `Recipe` variant to its leaf `Fn`.
//!
//! ## Limits
//!
//! - Each recipe arm lives in its own leaf module; this file only dispatches.

pub mod Inventory;

pub mod Lifecycle;

pub mod Projection;

pub fn Fn(Store:&Path, Element:&str, Recipe:Recipe) -> Result<String, String> {
	let Text = match Recipe {
		Recipe::Routes => Inventory::Routes::Fn(Store, Element)?,

		Recipe::Manifest => Inventory::Manifest::Fn(Store, Element)?,

		Recipe::Rails => Inventory::Rails::Fn(Store, Element)?,

		Recipe::Capabilities => Inventory::Capabilities::Fn(Store, Element)?,

		Recipe::Proxies => Inventory::Proxies::Fn(Store, Element)?,

		Recipe::Services => Inventory::Services::Fn(Store, Element)?,

		Recipe::Channels => Inventory::Channels::Fn(Store, Element)?,

		Recipe::Compositions => Inventory::Compositions::Fn(Store, Element)?,

		Recipe::Manifests => Inventory::Manifests::Fn(Store, Element)?,

		Recipe::Terminals => Lifecycle::Terminals::Fn(Store, Element)?,

		Recipe::Machines => Lifecycle::Machines::Fn(Store, Element)?,

		Recipe::States => Lifecycle::States::Fn(Store, Element)?,

		Recipe::Touches => Lifecycle::Touches::Fn(Store, Element)?,

		Recipe::Subscriptions => Lifecycle::Subscriptions::Fn(Store, Element)?,

		Recipe::Selections => Lifecycle::Selections::Fn(Store, Element)?,

		Recipe::Reducers => Lifecycle::Reducers::Fn(Store, Element)?,

		Recipe::Reductions => Lifecycle::Reductions::Fn(Store, Element)?,

		Recipe::Features => Projection::Features::Fn(Store, Element)?,

		Recipe::Requirement => Projection::Requirement::Fn(Store, Element)?,

		Recipe::Changes => Projection::Changes::Fn(Store, Element)?,

		Recipe::Checks => Projection::Checks::Fn(Store, Element)?,

		Recipe::Diagnostics => Projection::Diagnostics::Fn(Store, Element)?,

		Recipe::Schemas => Projection::Schemas::Fn(Store, Element)?,

		Recipe::Conditions => Projection::Conditions::Fn(Store, Element)?,

		Recipe::Receipts => Projection::Receipts::Fn(Store, Element)?,

		Recipe::Key => Projection::Key::Fn(Store, Element)?,

		Recipe::Replay => Projection::Replay::Fn(Store, Element)?,

		Recipe::Family(Name) => Projection::Family::Fn(Store, Element, Name)?,
	};

	Ok(Text)
}

use std::path::Path;

use super::Recipe;
