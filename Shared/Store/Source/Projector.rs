//! # Store::Projector: render one Element's Model projections from the store
//!
//! ## What this is
//!
//! The projector discovers what is on disk and renders it from the store: the
//! Element directories under `Element/` plus `Shared/Store`, and inside each
//! one the `Model/*.md` files that already exist. The file stem selects the
//! recipe (`Commands.md` -> Routes, `Services.md` -> Services, ...); one
//! uniform `Render` drives the available `Model::*` renderers.
//!
//! ## Why it exists
//!
//! The table of Elements and projections was hand-written (`Projections! {
//! "Mountain" => ... }`). Now the layout itself is the table: add an Element
//! directory or a `Model/*.md` file and the projector sees it; nothing lists
//! names by hand.
//!
//! ## What it refuses
//!
//! - A `Model/*.md` whose stem names no recipe: named, never silently skipped.
//! - A write failure: returned, never swallowed.

use std::path::{Path, PathBuf};

use rayon::prelude::*;

use crate::Model;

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

	Requirements("Requirements"),

	Changes("Changes"),

	Checks("Checks"),

	Diagnostics("Diagnostics"),

	Keys("Keys"),

	Receipts("Receipts"),

	Schemas("Schemas"),

	Conditions("Conditions"),
}

/// Render one projection by recipe from the store's tables.
fn Render(Store:&Path, Element:&str, Recipe:Recipe) -> Result<String, String> {
	let Text = match Recipe {
		Recipe::Routes => {
			let Rows = crate::Route::Read(Store).unwrap_or_default();

			Model::Routes(Element, "working-tree", &Rows)
		},

		Recipe::Manifest => {
			let Routes = crate::Route::Read(Store).unwrap_or_default();

			let Active = crate::Selection::Active(Store)?;

			let Capabilities =
				crate::Capability::Read(Store).unwrap_or_default();

			let Compositions =
				crate::Composition::Read(Store).unwrap_or_default();

			let (Rails, _) = crate::Rail::Reduce(
				&Capabilities,
				&Compositions,
				&Routes,
				&Active.Composition,
				&[],
			)
			.unwrap_or((Vec::new(), Vec::new()));

			match Compositions.iter().find(|Each| Each.Id == Active.Composition)
			{
				Some(Composition) => {
					let Manifest = crate::Manifest::Derive_From_Rails(
						Composition,
						&Rails,
						&Capabilities,
						&Routes,
					);

					Model::Manifests(Element, "working-tree", &[Manifest])
				},

				None => String::new(),
			}
		},

		Recipe::Rails => {
			let Rows = crate::Rail::Read(Store).unwrap_or_default();

			Model::Rails(Element, "working-tree", &Rows)
		},

		Recipe::Capabilities => {
			let Rows = crate::Capability::Read(Store).unwrap_or_default();

			Model::Capabilities(Element, "working-tree", &Rows)
		},

		Recipe::Proxies => {
			let Rows = crate::Proxy::Read(Store).unwrap_or_default();

			Model::Proxies(Element, "working-tree", &Rows)
		},

		Recipe::Services => {
			let Rows = crate::Service::Read(Store).unwrap_or_default();

			Model::Services(Element, "working-tree", &Rows)
		},

		Recipe::Channels => {
			let Rows = crate::Channel::Read(Store).unwrap_or_default();

			Model::Channels(Element, "working-tree", &Rows)
		},

		Recipe::Compositions => {
			let Rows = crate::Composition::Read(Store).unwrap_or_default();

			Model::Compositions(Element, "working-tree", &Rows)
		},

		Recipe::Manifests => {
			let Rows = crate::Manifest::Read(Store).unwrap_or_default();

			Model::Manifests(Element, "working-tree", &Rows)
		},

		Recipe::Terminals => {
			let Rows = crate::Terminal::Read(Store).unwrap_or_default();

			Model::Terminals(Element, "working-tree", &Rows)
		},

		Recipe::Machines => {
			let Rows = crate::Machine::Read(Store).unwrap_or_default();

			Model::Machines(Element, "working-tree", &Rows)
		},

		Recipe::States => {
			let Rows = crate::Machine::Read(Store).unwrap_or_default();

			Model::States(Element, "working-tree", &Rows)
		},

		Recipe::Touches => {
			let Rows = crate::Rail::Read_Touches(Store).unwrap_or_default();

			Model::Touches(Element, "working-tree", &Rows)
		},

		Recipe::Subscriptions => {
			let Rows = crate::Subscription::Read(Store).unwrap_or_default();

			Model::Subscriptions(Element, "working-tree", &Rows)
		},

		Recipe::Selections => {
			let Rows = crate::Selection::Read(Store).unwrap_or_default();

			Model::Selections(Element, "working-tree", &Rows)
		},

		Recipe::Reducers => {
			let Rows = crate::Reducer::Read(Store).unwrap_or_default();

			Model::Reducers(Element, "working-tree", &Rows)
		},

		Recipe::Reductions => {
			let Rows = crate::Reduction::Read(Store).unwrap_or_default();

			Model::Reductions(Element, "working-tree", &Rows)
		},

		Recipe::Features => {
			let Rows = crate::Feature::Read(Store).unwrap_or_default();

			Model::Features(Element, "working-tree", &Rows)
		},

		Recipe::Requirements => {
			let Rows = crate::Requirements::Records();

			Model::Requirements(Element, "working-tree", &Rows)
		},

		Recipe::Changes => {
			let Rows = crate::Change::Read(Store).unwrap_or_default();

			// A per-Element projection shows only that Element's rows: the
			// journal is one table, each Element's Model/Changes.md is the
			// slice of it whose subject lives under Element/<X>/.
			let Rows:Vec<crate::Change::Type> =
				if Element == "Land" || Element == "Store" {
					Rows
				} else {
					let Prefix = format!("Element/{Element}/");

					Rows.into_iter()
						.filter(|Each| Each.Path.starts_with(&Prefix))
						.collect()
				};

			Model::Changes(Element, "working-tree", &Rows)
		},

		Recipe::Checks => {
			let Rows = crate::Check::Read(Store).unwrap_or_default();

			Model::Checks(Element, "working-tree", &Rows)
		},

		Recipe::Diagnostics => {
			let Rows =
				crate::Check::Read_Diagnostics(Store).unwrap_or_default();

			Model::Diagnostics(Element, "working-tree", &Rows)
		},

		Recipe::Schemas => {
			let Rows = crate::Schema::Read(Store).unwrap_or_default();

			Model::Schemas(Element, "working-tree", &Rows)
		},

		Recipe::Conditions => {
			let Rows = crate::Condition::Read(Store).unwrap_or_default();

			Model::Conditions(Element, "working-tree", &Rows)
		},

		Recipe::Receipts => {
			let Rows = crate::Receipt::Read(Store).unwrap_or_default();

			Model::Receipts(Element, "working-tree", &Rows)
		},

		Recipe::Keys => {
			let Rows = crate::Keys::Read(Store).unwrap_or_default();

			Model::Keys(Element, "working-tree", &Rows)
		},

		Recipe::Replay => {
			let State = crate::Replay::Fn(Store)?;

			Model::Replay(Element, "working-tree", &State)
		},

		Recipe::Family(Name) => {
			let One = crate::Family::All()
				.into_iter()
				.find(|Each| Each.Name == Name)
				.ok_or_else(|| format!("family `{Name}` is not declared"))?;

			let Rows = (One.Rows)(Store)?;

			Model::Family(Element, "working-tree", &One, &Rows)
		},
	};

	Ok(Text)
}

/// Project one Element's Model files from the store; returns the files written.
///
/// For `All`/`all`, `Dir` is the Land root and the Elements are discovered from
/// `Element/*` and `Shared/Store`; otherwise `Dir` is the Element's crate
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

	if !ModelDir.is_dir() {
		return Err(format!(
			"element `{Element}` has no Model directory at {}",
			ModelDir.display()
		));
	}

	let mut Files:Vec<(String, Recipe)> = Vec::new();

	for Entry in std::fs::read_dir(&ModelDir)
		.map_err(|Each| format!("{}: {Each}", ModelDir.display()))?
	{
		let At = Entry.map_err(|Each| format!("{Each}"))?.path();

		if At.extension().and_then(|Each| Each.to_str()) != Some("md") {
			continue;
		}

		let Stem = At
			.file_stem()
			.and_then(|Each| Each.to_str())
			.unwrap_or_default()
			.to_string();

		match Recipe_Of(&Stem) {
			Some(Recipe) => Files.push((format!("{Stem}.md"), Recipe)),

			None => {
				return Err(format!(
					"projection `{}` names no recipe (available: Commands, \
					 Manifest, Rails, Capabilities, Proxies, Services, \
					 Channels, Reducers, Reductions, Features, Requirements, \
					 Changes, Checks, Diagnostics, Keys)",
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
			let Text = Render(Store, Element, *Recipe)?;

			Model::Write(Dir, File.as_str(), &Text)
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

	let Text = std::fs::read_to_string(&Manifest)
		.map_err(|Each| format!("{}: {Each}", Manifest.display()))?;

	let Parsed:toml::Value = toml::from_str(&Text)
		.map_err(|Each| format!("{}: {Each}", Manifest.display()))?;

	let Members = Parsed
		.get("workspace")
		.and_then(|Each| Each.get("members"))
		.and_then(|Each| Each.as_array())
		.ok_or_else(|| {
			format!("{}: no [workspace] members", Manifest.display())
		})?;

	let mut Out:Vec<(String, PathBuf)> = Vec::new();

	for Member in Members {
		let Some(Relative) = Member.as_str() else {
			continue;
		};

		let Trimmed = Relative.trim_end_matches('/');

		if !(Trimmed.starts_with("Element/") || Trimmed == "Shared/Store") {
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

					Path.extension().and_then(|Each| Each.to_str())
						!= Some("md")
						|| Recipe_Of(
							Path.file_stem()
								.and_then(|Each| Each.to_str())
								.unwrap_or_default(),
						)
						.is_some()
				})
			})
			.unwrap_or(false);

		if Owned {
			let Name = if Trimmed == "Shared/Store" {
				String::from("Store")
			} else {
				Trimmed.rsplit('/').next().unwrap_or(Trimmed).to_string()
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
		let Name =
			At.file_name().and_then(|Each| Each.to_str()).unwrap_or("Model");

		let Text = std::fs::read_to_string(At).unwrap_or_default();

		Parts.push(format!("{Name}={}", Model::Digest_Of(&Text)));
	}

	// The receipt records the selection it was projected under: the same files
	// under a different active composition/destination digest to a different
	// output digest.
	let Selection = crate::Selection::Active(Store)
		.map(|Each| format!("{}+{}", Each.Composition, Each.Destination))
		.unwrap_or_else(|_| String::from("none"));

	Parts.push(format!("Selection={}", Model::Digest_Of(&Selection)));

	let Output = Model::Digest_Of(&Parts.join(";"));

	let Short:String = Output.chars().take(12).collect();

	let Row = crate::Receipt::Type {
		Element:Element.to_string(),

		Id:format!("project:{Short}"),

		Rule:String::from("store:project"),

		Revision:String::from("working-tree"),

		Output,

		Gate:String::from("cargo test -p Build"),

		Verdict:String::from("projected"),
	};

	let Projection = format!("Element/{Element}/Model");

	if let Err(Why) =
		crate::Receipt::Write_With(Store, &[Row], "store:project", &Projection)
	{
		eprintln!("store: receipt refused: {Why}");
	}
}
