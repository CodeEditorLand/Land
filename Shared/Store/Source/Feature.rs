//! # Store::Feature: a capability as an Element-owned unit
//!
//! ## What this is
//!
//! `Feature` rows: `{ Id, Element, Capability, Reducer, Macro, Checks, Rails }`
//! - one authored row per feature tying together the capability, the reducer
//! that reduces it, the macro that expands it and the rails it owns.
//!
//! ## Why it exists
//!
//! A feature is more than a capability id: it names its owner, its reducer, its
//! macro and its checks. The REPL and the gates read features from the store;
//! the implementation stays in the Element.
//!
//! ## What it refuses
//!
//! - A feature without an id, element or capability: refused at write.

use std::path::Path;

use redb::{ReadableDatabase, ReadableTable};
use serde::{Deserialize, Serialize};

use bbtree::unsync::BBTreeMap;

use crate::Table;

/// The record schema this module writes.
pub const SCHEMA:&str = "Land.Knowledge.Feature/dev";

/// One feature.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Type {
	pub Id:String,

	pub Element:String,

	pub Capability:String,

	pub Reducer:String,

	pub Macro:String,

	pub Checks:Vec<String>,

	pub Rails:Vec<String>,

	/// The VSCode declaration (`module#Name`) that powers this feature; empty
	/// is a hole: no declaration with the capability's name (or its
	/// `I`-prefixed form) exists in the Schema table.
	#[serde(default)]
	pub Type:String,
}

impl Type {
	pub fn Key(&self) -> String { self.Id.clone() }
}

/// Meaning-aware aliases: a capability id that has no declaration of its own
/// name maps to the VSCode type that carries the same meaning.
pub const Type_Aliases:&[(&str, &[&str])] = &[
	("CommandRelay", &["ICommandService"]),
	(
		"DocumentService",
		&["IFileService", "ITextFileService", "IDocumentService"],
	),
	(
		"Window",
		&["IWindowsMainService", "IWindowState", "IWindowConfiguration"],
	),
];

/// Derive Feature rows from the VSCode declarations (`Store::Schema`) and the
/// capabilities/routes the build already records. The VSCode type is the power
/// source: a capability id is resolved to a declaration named `Id` or `I{Id}`;
/// when none exists the row is kept with an empty `Type` (a named hole).
pub fn Derive(Store:&Path) -> Result<Vec<Type>, String> {
	let Capabilities = crate::Capability::Read(Store)?;

	let Routes = crate::Route::Read(Store)?;

	let Schema = crate::Schema::Read(Store)?;

	// Both tables are asked about by name, once per capability. Indexed here,
	// the search is a lookup; scanned inline, it was a pass over every schema
	// row per capability - and two `format!` allocations per row per pass,
	// because the candidate spellings were built inside the predicate.
	let Schema_By_Name:BBTreeMap<&str, &crate::Schema::Type> =
		Schema.iter().map(|Each| (Each.Name.as_str(), Each)).collect();

	let mut Routes_By_Capability:BBTreeMap<&str, Vec<&crate::Route::Type>> =
		BBTreeMap::new();

	for Route in &Routes {
		Routes_By_Capability
			.entry(Route.Capability.as_str())
			.or_default()
			.push(Route);
	}

	let mut Out:Vec<Type> = Vec::new();

	for Capability in &Capabilities {
		let Aliases:Vec<&str> = Type_Aliases
			.iter()
			.find(|(Name, _)| *Name == Capability.Id)
			.map(|(_, List)| List.to_vec())
			.unwrap_or_default();

		let Named = |Spelling:String| -> Option<&crate::Schema::Type> {
			Schema_By_Name.get(Spelling.as_str()).copied()
		};

		let Found = Aliases
			.iter()
			.find_map(|Alias| Schema_By_Name.get(*Alias).copied())
			.or_else(|| {
				Named(Capability.Id.clone())
					.or_else(|| Named(format!("I{}", Capability.Id)))
			})
			.or_else(|| {
				Named(format!("{}Service", Capability.Id))
					.or_else(|| Named(format!("I{}Service", Capability.Id)))
			});

		let (Type, Element) = match Found {
			Some(One) => {
				let Element = if One.Module.starts_with("vs/workbench/api") {
					"Cocoon"
				} else if One.Module.starts_with("vs/workbench") {
					"Sky"
				} else if One.Module.starts_with("vs/platform") {
					"Wind"
				} else {
					Capability.Provided_By.as_str()
				};

				(One.Id.clone(), Element.to_string())
			},

			None => (String::new(), Capability.Provided_By.clone()),
		};

		let mut Rails:Vec<String> =
			vec![format!("Capability/{}", Capability.Id)];

		match Routes_By_Capability.get(Capability.Id.as_str()) {
			Some(Named) => {
				for Route in Named {
					Rails.push(format!("Route/{}", Route.Command));
				}
			},

			None => {},
		}

		Out.push(Type {
			Id:Capability.Id.clone(),

			Element:Element.clone(),

			Capability:Capability.Id.clone(),

			Reducer:String::from("Rail::Reduce"),

			Macro:format!(
				"{}/Macro",
				if Element.is_empty() { "Unknown" } else { &Element }
			),

			Checks:vec![String::from("Rails_Current")],

			Rails,

			Type,
		});
	}

	Ok(Out)
}

/// Replace the feature table with the rows.
pub fn Write(Store:&Path, Rows:&[Type]) -> Result<usize, String> {
	let Inner = crate::Open::Write(Store)?;

	let Write = Inner.begin_write().map_err(|Each| format!("{Each}"))?;

	{
		let mut At = Write
			.open_table(Table::Feature)
			.map_err(|Each| format!("{Each}"))?;

		let Keys:Vec<String> = At
			.iter()
			.map_err(|Each| format!("{Each}"))?
			.filter_map(|Each| {
				Each.ok().map(|(Key, _)| Key.value().to_string())
			})
			.collect();

		for Key in Keys {
			At.remove(Key.as_str()).map_err(|Each| format!("{Each}"))?;
		}

		for Each in Rows {
			if Each.Id.is_empty()
				|| Each.Element.is_empty()
				|| Each.Capability.is_empty()
			{
				return Err(String::from(
					"a feature needs an id, an element and a capability",
				));
			}

			let Bytes =
				serde_json::to_vec(Each).map_err(|Each| format!("{Each}"))?;

			At.insert(Each.Key().as_str(), Bytes.as_slice())
				.map_err(|Each| format!("{Each}"))?;
		}
	}

	Write.commit().map_err(|Each| format!("{Each}"))?;

	Ok(Rows.len())
}

/// Every feature the store holds, sorted by id.
pub fn Read(Store:&Path) -> Result<Vec<Type>, String> {
	let Inner = crate::Open::Read(Store)?;

	let Read = Inner.begin_read().map_err(|Each| format!("{Each}"))?;

	let Rows = crate::Rows::Bytes(&Read, Table::Feature)?;

	let mut Out:Vec<Type> = crate::Rows::Parse(Rows, |Key, Bytes| {
		serde_json::from_slice(Bytes).map_err(|Problem| {
			format!("feature `{}`: {Problem}", Key)
		})
	})?;

	Out.sort_by(|A, B| A.Key().cmp(&B.Key()));

	Ok(Out)
}
