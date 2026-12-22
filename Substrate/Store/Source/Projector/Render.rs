//! # LibraryStore::Projector::Render: route a recipe to its render leaf
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Element>, <Recipe>) -> Result<String, String>`: renders one
//!   projection by recipe, routing each `Recipe` variant to its leaf `Fn`.
//!
//! ## Limits
//!
//! - Each recipe arm lives in its own leaf module; this file only dispatches.

use std::path::Path;

use super::Recipe;

pub mod Routes;

pub mod Manifest;

pub mod Rails;

pub mod Capabilities;

pub mod Proxies;

pub mod Services;

pub mod Channels;

pub mod Compositions;

pub mod Manifests;

pub mod Terminals;

pub mod Machines;

pub mod States;

pub mod Touches;

pub mod Subscriptions;

pub mod Selections;

pub mod Reducers;

pub mod Reductions;

pub mod Features;

pub mod Requirement;

pub mod Changes;

pub mod Checks;

pub mod Diagnostics;

pub mod Schemas;

pub mod Conditions;

pub mod Receipts;

pub mod Key;

pub mod Replay;

pub mod Family;

pub fn Fn(Store:&Path, Element:&str, Recipe:Recipe) -> Result<String, String> {

	let Text = match Recipe {
		Recipe::Routes => Routes::Fn(Store, Element)?,

		Recipe::Manifest => Manifest::Fn(Store, Element)?,

		Recipe::Rails => Rails::Fn(Store, Element)?,

		Recipe::Capabilities => Capabilities::Fn(Store, Element)?,

		Recipe::Proxies => Proxies::Fn(Store, Element)?,

		Recipe::Services => Services::Fn(Store, Element)?,

		Recipe::Channels => Channels::Fn(Store, Element)?,

		Recipe::Compositions => Compositions::Fn(Store, Element)?,

		Recipe::Manifests => Manifests::Fn(Store, Element)?,

		Recipe::Terminals => Terminals::Fn(Store, Element)?,

		Recipe::Machines => Machines::Fn(Store, Element)?,

		Recipe::States => States::Fn(Store, Element)?,

		Recipe::Touches => Touches::Fn(Store, Element)?,

		Recipe::Subscriptions => Subscriptions::Fn(Store, Element)?,

		Recipe::Selections => Selections::Fn(Store, Element)?,

		Recipe::Reducers => Reducers::Fn(Store, Element)?,

		Recipe::Reductions => Reductions::Fn(Store, Element)?,

		Recipe::Features => Features::Fn(Store, Element)?,

		Recipe::Requirement => Requirement::Fn(Store, Element)?,

		Recipe::Changes => Changes::Fn(Store, Element)?,

		Recipe::Checks => Checks::Fn(Store, Element)?,

		Recipe::Diagnostics => Diagnostics::Fn(Store, Element)?,

		Recipe::Schemas => Schemas::Fn(Store, Element)?,

		Recipe::Conditions => Conditions::Fn(Store, Element)?,

		Recipe::Receipts => Receipts::Fn(Store, Element)?,

		Recipe::Key => Key::Fn(Store, Element)?,

		Recipe::Replay => Replay::Fn(Store, Element)?,

		Recipe::Family(Name) => Family::Fn(Store, Element, Name)?,
	};

	Ok(Text)
}
