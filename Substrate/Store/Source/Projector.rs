//! # LibraryStore::Projector: render one Element's Model projections from the store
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

use std::path::{Path, PathBuf};

use rayon::prelude::*;

use crate::Model;

pub mod Render;

/// The recipe table, declared once: each recipe names its `Model/<Stem>.md`
/// stems.
macro_rules! Recipes {

	($( $Variant:ident ( $($Stem:literal),+ $(,)? ) ),* $(,)?) => {
		#[derive(Clone, Copy)]
		enum Recipe {
			$($Variant),*,

			Family(&'static str),
		}

		fn Recipe_Of(Stem:&str) -> Option<Recipe> {
			match Stem {
				$( $($Stem => Some(Recipe::$Variant),)+ )*

				Other => crate::Family::All()
					.into_iter()
					.find(|Each| Each.Title == Other)
					.map(|Each| Recipe::Family(Each.Name)),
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
	Store:&Path,

	Element:&str,

	Dir:&Path,
) -> Result<Vec<PathBuf>, String> {

	if Element == "All" || Element == "all" {
		let mut All:Vec<PathBuf> = Vec::new();

		for (Name, At) in Discover(Dir)? {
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

	let mut Files:Vec<(String, Recipe)> = Vec::new();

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
	let Rendered:Vec<Result<PathBuf, String>> = Files
		.par_iter()
		.map(|(File, Recipe):&(String, Recipe)| -> Result<PathBuf, String> {
			let Text = Render::Fn(Store, Element, *Recipe)?;

			Projective::File::Write(Dir, File.as_str(), &Text)
		})
		.collect();

	let mut Out:Vec<PathBuf> = Vec::new();

	for Each in Rendered {
		Out.push(Each?);
	}

	Record(Store, Element, &Out);

	Ok(Out)
}

/// Discover the Elements from Cargo's own workspace manifest: the members of
/// `<Root>/Cargo.toml` whose crate directory holds a projector-owned `Model/`.
fn Discover(Root:&Path) -> Result<Vec<(String, PathBuf)>, String> {

	let Manifest = Root.join("Cargo.toml");

	let Text =
		S!(Context(std::fs::read_to_string(&Manifest), Manifest.display()))?;

	let Parsed:toml::Value =
		S!(Context(toml::from_str(&Text), Manifest.display()))?;

	let Members = S!(Require(
		Parsed
			.get("workspace")
			.and_then(|Each| Each.get("members"))
			.and_then(|Each| Each.as_array()),

		format!("{}: no [workspace] members", Manifest.display())
	))?;

	let mut Out:Vec<(String, PathBuf)> = Vec::new();

	for Member in Members {
		let Relative = S!(Let_Some(Member.as_str(), Relative, {
			continue;
		}));

		let Trimmed = Relative.trim_end_matches('/');

		if !(Trimmed.starts_with("Element/") || Trimmed == "Substrate/Store") {
			continue;
		}

		let At = Root.join(Trimmed);

		let ModelDir = At.join("Model");

		if !ModelDir.is_dir() {
			continue;
		}

		// Only projector-owned Elements: every Model/*.md stem must name a
		// recipe. Rest's Model is emitted by Rest's own derivation (Schemas,
		// Conditions, Receipts, ...), so it is not picked up here.
		let Owned = std::fs::read_dir(&ModelDir)
			.map(|Entries| {
				Entries.filter_map(|Each| Each.ok()).all(|Each| {
					let Path = Each.path();

					S!(Extension(Path)) != Some("md")

						|| Recipe_Of(&S!(Path.file_stem()
								|> Map(|Each| S!(Each.to_str() |> Default))
								|> Default))
						.is_some()
				})
			})
			.unwrap_or(false);

		if Owned {
			let Name = if Trimmed == "Substrate/Store" {
				String::from("Store")
			} else {
				S!(Or(Trimmed.rsplit('/').next(), Trimmed)).to_string()
			};

			Out.push((Name, At));
		}
	}

	Out.sort_by(|A, B| A.0.cmp(&B.0));

	Ok(Out)
}

/// Record the run as a Receipt: the digest of every file the run wrote.
fn Record(Store:&Path, Element:&str, Files:&[PathBuf]) {

	if Files.is_empty() {
		return;
	}

	let mut Parts:Vec<String> = Vec::new();

	for At in Files {
		let Name = S!(At |> Name |> Or("Model"));

		let Text = S!(std::fs::read_to_string(At) |> Default);

		Parts.push(format!("{Name}={}", Projective::File::Digest_Of(&Text)));
	}

	// The receipt records the selection it was projected under: the same files
	// under a different active composition/destination digest to a different
	// output digest.
	let Selection = crate::Selection::Active(Store)
		.map(|Each| format!("{}+{}", Each.Composition, Each.Host))
		.unwrap_or_else(|_| String::from("none"));

	Parts
		.push(format!("Selection={}", Projective::File::Digest_Of(&Selection)));

	let Output = Projective::File::Digest_Of(&Parts.join(";"));

	let Short:String = Output.chars().take(12).collect();

	let Row = crate::Receipt::Type {
		Element:Element.to_string(),

		Gate:String::from("cargo test -p Build"),

		ID:format!("project:{Short}"),

		Output,

		Revision:String::from("working-tree"),

		Rule:String::from("store:project"),

		Verdict:String::from("projected"),
	};

	let Projection = format!("Element/{Element}/Model");

	if let Err(Why) =
		crate::Receipt::Write_With(Store, &[Row], "store:project", &Projection)

	{
		eprintln!("store: receipt refused: {Why}");
	}
}
