//! # LibraryStore::Build::Projector: render one Element's Model projections from the store
//!
//! ## Contract
//!
//! - The projector MUST discover Element directories under `Element/` plus
//!   `Substrate/Store` and their existing `Model/*.md`, selecting the recipe by
//!   file stem and driving the uniform `Render`.
//! - A `Model/*.md` whose stem names no recipe MUST be named, never silently
//!   skipped; a write failure MUST be returned, never swallowed.
//!
//! ## Limits
//!
//! - The layout itself is the table; adding an Element directory or model file
//!   needs no hand-written list.
//! - No `Projections!` name table.

pub mod Render;

/// The recipe table, declared once: each recipe names its `Model/<Stem>.md`
/// stems.
macro_rules! Recipes {

	($( $Variant:ident ( $($Stem:literal),+ $(,)? ) ),* $(,)?) => {
		#[derive(Clone)]
		pub enum Recipe {
			$($Variant),*,

			Family(String),
		}

		fn Recipe_Of(Stem:&str) -> Option<Recipe> {
			match Stem {
				$( $($Stem => Some(Recipe::$Variant),)+ )*

				Other => crate::Foundation::Family::All::Fn()
					.into_iter()
					.find(|Each| Each.Title() == Other)
					.map(|Each| Recipe::Family(Each.Name())),
			}
		}
	};
}

Recipes! {

	Replay("Replay"),

	Routes("Commands", "Routes"),

	Manifest("Manifest"),

	Terminals("Terminals"),

	Rails("Rails"),

	Capabilities("Capabilities"),

	Proxies("Proxies"),

	Services("Services"),

	Channels("Channels"),

	Compositions("Compositions"),

	Manifests("Manifests"),

	Machines("Machines"),

	States("States"),

	Touches("Touches"),

	Subscriptions("Subscriptions"),

	Selections("Selections"),

	Reducers("Reducers"),

	Reductions("Reductions"),

	Features("Features"),

	Requirement("Requirement"),

	Changes("Changes"),

	Checks("Checks"),

	Diagnostics("Diagnostics"),

	Key("Key"),

	Receipts("Receipts"),

	Schemas("Schemas"),

	Conditions("Conditions"),
}

/// Project one Element's Model files from the store; returns the files written.
///
/// For `All`/`all`, `Dir` is the Land root and the Elements are discovered from
/// `Element/*` and `Substrate/Store`; otherwise `Dir` is the Element's crate
/// directory and its `Model/*.md` files are the projection list.
pub fn Fn(
	Store: &Path,

	Element: &str,

	Dir: &Path,
) -> Result<Vec<PathBuf>, String> {
	if Element == "All" || Element == "all" {
		let mut All: Vec<PathBuf> = Vec::new();

		for (Name, At) in Discover::Fn(Dir)? {
			All.extend(Fn(Store, &Name, &At)?);
		}

		return Ok(All);
	}

	let ModelDir = Dir.join("Model");

	S!(Guard(
		ModelDir.is_dir(),
		format!(
			"element `{Element}` has no Model directory at {}",
			ModelDir.display()
		)
	));

	let mut Files: Vec<(String, Recipe)> = Vec::new();

	for Entry in S!(Context(std::fs::read_dir(&ModelDir), ModelDir.display()))?
	{
		let At = S!(Try(Entry))?.path();

		if S!(Extension(At)) != Some("md") {
			continue;
		}

		let Stem = S!(At
			.file_stem()
			.and_then(|Each| Each.to_str())
			|> Default)
		.to_string();

		match Recipe_Of(&Stem) {
			Some(Recipe) => Files.push((format!("{Stem}.md"), Recipe)),

			None => {
				return Err(format!(
					"projection `{}` names no recipe (available: Commands, \
					 Manifest, Rails, Capabilities, Proxies, Services, \
					 Channels, Reducers, Reductions, Features, Requirement, \
					 Changes, Checks, Diagnostics, Key)",
					At.display()
				));
			},
		}
	}

	Files.sort_by(|A, B| A.0.cmp(&B.0));

	// Each Model file is its own store read, render and write, so the files
	// run on rayon's pool; the outputs are collected in file order and the
	// receipt is recorded once, after every write landed.
	let Rendered: Vec<Result<PathBuf, String>> = Files
		.par_iter()
		.map(|(File, Recipe): &(String, Recipe)| -> Result<PathBuf, String> {
			let Text = Render::Fn(Store, Element, Recipe.clone())?;

			Projective::File::Write::Fn(Dir, File.as_str(), &Text)
		})
		.collect();

	let mut Out: Vec<PathBuf> = Vec::new();

	for Each in Rendered {
		Out.push(Each?);
	}

	Record::Fn(Store, Element, &Out);

	Ok(Out)
}

pub mod Discover;

pub mod Record;

use std::path::{Path, PathBuf};

use rayon::prelude::*;

use crate::Build::Model;
