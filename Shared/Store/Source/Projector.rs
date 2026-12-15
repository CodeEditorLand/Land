//! # Store::Projector: render one Element's Model projections from the store
//!
//! ## What this is
//!
//! The one projector the `store` binary and the REPL both call. The Element ->
//! File -> Recipe table is declarative (`Projections!`), and one uniform `Render`
//! drives the available `Model::*` renderers by recipe: no hand-written `match
//! Element` with repeated `Put(...)` blocks.
//!
//! ## Why it exists
//!
//! Projections were a hand-written per-Element match: every new projection meant
//! editing a long arm by hand. The table says *what* is projected where; the recipe
//! says *how*; the macro expands the dispatch from the table.
//!
//! ## What it refuses
//!
//! - An unknown Element: named, with the supported list.
//! - A write failure: returned, never swallowed.

use std::path::{Path, PathBuf};

use crate::Model;

/// How one projection is rendered from the store.
#[derive(Clone, Copy)]
enum Recipe {
	Routes,

	Manifest,

	Rails,

	Capabilities,

	Proxies,

	Services,

	Channels,

	Reducers,

	Reductions,

	Features,

	Requirements,

	Changes,

	Checks,

	Diagnostics,

	Keys,
}

fn Put(Dir:&Path, Name:&str, Text:&str, Out:&mut Vec<PathBuf>) -> Result<(), String> {
	let At = Model::Write(Dir, Name, Text)?;

	Out.push(At);

	Ok(())
}

/// The declarative projection table: Element -> [ (File, Recipe) ].
macro_rules! Projections {
	($( $Element:literal => { $( $File:literal : $Recipe:ident ),* $(,)? } ),* $(,)?) => {
		const ELEMENTS:&[&str] = &[ $($Element),* ];

		fn Dispatch(Store:&Path, Element:&str, Dir:&Path, Out:&mut Vec<PathBuf>) -> Result<bool, String> {
			match Element {
				$(
					$Element => {
						$(
							Put(Dir, $File, &Render(Store, $Element, Recipe::$Recipe)?, Out)?;
						)*

						Ok(true)
					},
				)*

				_ => Ok(false),
			}
		}
	};
}

Projections! {
	"Mountain" => {
		"Commands.md": Routes,
		"Manifest.md": Manifest,
		"Rails.md": Rails,
		"Capabilities.md": Capabilities,
	},
	"Cocoon" => {
		"Proxies.md": Proxies,
		"Services.md": Services,
	},
	"Wind" => {
		"Channels.md": Channels,
		"Services.md": Services,
	},
	"Sky" => {
		"Commands.md": Routes,
	},
	"Maintain" => {
		"Reductions.md": Reductions,
		"Features.md": Features,
	},
	"Store" => {
		"Requirements.md": Requirements,
		"Changes.md": Changes,
		"Routes.md": Routes,
		"Reducers.md": Reducers,
		"Features.md": Features,
		"Checks.md": Checks,
		"Diagnostics.md": Diagnostics,
		"Reductions.md": Reductions,
		"Keys.md": Keys,
	},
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

			let Capabilities = crate::Capability::Read(Store).unwrap_or_default();

			let Compositions = crate::Composition::Read(Store).unwrap_or_default();

			let (Rails, _) = crate::Rail::Reduce(&Capabilities, &Compositions, &Routes, &Active.Composition, &[])
				.unwrap_or((Vec::new(), Vec::new()));

			match Compositions.iter().find(|Each| Each.Id == Active.Composition) {
				Some(Composition) => {
					let Manifest = crate::Manifest::Derive_From_Rails(Composition, &Rails, &Capabilities, &Routes);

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

			Model::Changes(Element, "working-tree", &Rows)
		},

		Recipe::Checks => {
			let Rows = crate::Check::Read(Store).unwrap_or_default();

			Model::Checks(Element, "working-tree", &Rows)
		},

		Recipe::Diagnostics => {
			let Rows = crate::Check::Read_Diagnostics(Store).unwrap_or_default();

			Model::Diagnostics(Element, "working-tree", &Rows)
		},

		Recipe::Keys => {
			let Rows = crate::Keys::Read(Store).unwrap_or_default();

			Model::Keys(Element, "working-tree", &Rows)
		},
	};

	Ok(Text)
}

/// Project one Element's Model files from the store; returns the files written.
pub fn Fn(Store:&Path, Element:&str, Dir:&Path) -> Result<Vec<PathBuf>, String> {
	if Element == "All" || Element == "all" {
		let mut All:Vec<PathBuf> = Vec::new();

		for Name in ELEMENTS {
			All.extend(Fn(Store, Name, &Dir.join(Location(Name)))?);
		}

		return Ok(All);
	}

	let mut Out:Vec<PathBuf> = Vec::new();

	if !Dispatch(Store, Element, Dir, &mut Out)? {
		return Err(format!(
			"unknown element `{Element}` (expected one of {})",
			ELEMENTS.join(", ")
		));
	}

	Record(Store, Element, &Out);

	Ok(Out)
}

/// Where an Element's Model directory sits relative to the Land root.
fn Location(Element:&str) -> &'static str {
	match Element {
		"Mountain" => "Element/Mountain",

		"Cocoon" => "Element/Cocoon",

		"Wind" => "Element/Wind",

		"Sky" => "Element/Sky",

		"Maintain" => "Element/Maintain",

		_ => "Shared/Store",
	}
}

/// Record the run as a Receipt: the digest of every file the run wrote.
fn Record(Store:&Path, Element:&str, Files:&[PathBuf]) {
	if Files.is_empty() {
		return;
	}

	let mut Parts:Vec<String> = Vec::new();

	for At in Files {
		let Name = At.file_name().and_then(|Each| Each.to_str()).unwrap_or("Model");

		let Text = std::fs::read_to_string(At).unwrap_or_default();

		Parts.push(format!("{Name}={}", Model::Digest_Of(&Text)));
	}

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

	if let Err(Why) = crate::Receipt::Write(Store, &[Row], "store:project", &Projection) {
		eprintln!("store: receipt refused: {Why}");
	}
}
