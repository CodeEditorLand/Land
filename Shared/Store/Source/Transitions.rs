//! # Store::Transitions: candidate transitions from state families and events
//!
//! ## What this is
//!
//! `Transitions::Derive(Store, Family)` reads one `StateFamily` (its `Members`
//! are the states) and the `Event` rows declared in the same module, and emits
//! candidate transitions `{ From, Event, To, Guard }`: every state may take
//! every event of its module, targetless (`To: "Any"`) and guarded by the event
//! name. The candidates are derived on demand - the authored `Machine` table is
//! not rewritten by this pass.
//!
//! ## Why it exists
//!
//! The state families and the `onDid*` events are facts already in the store;
//! the candidate transitions between them are a pure read of those two tables.
//!
//! ## What it refuses
//!
//! - An unknown family name: refused by name.
//! - A family with no events in its module: an empty list, never a guess.

use std::path::Path;

use FactoryMacro::T;

/// One candidate transition.
pub struct Row {

	pub From:String,

	pub Event:String,

	pub To:String,

	pub Guard:String,
}

/// Derive the candidate transitions of one state family.
pub fn Derive(Store:&Path, Family:&str) -> Result<Vec<Row>, String> {

	let Families = crate::StateFamily::Read(Store)?;

	let Families:Vec<&crate::StateFamily::Type> =
		Families.iter().filter(|Each| Each.Name == Family).collect();

	if Families.is_empty() {
		return Err(format!("transitions: state family `{Family}` is absent"));
	}

	let Events = T!(crate::Event::Read(Store) |> Default);

	let mut Out = Vec::new();

	for One in Families {
		for Event in Events.iter().filter(|Each| Each.Module == One.Module) {
			for From in &One.Members {
				Out.push(Row {
					From:From.clone(),

					Event:Event.Name.clone(),

					To:String::from("Any"),

					Guard:Event.Name.clone(),
				});
			}
		}
	}

	Ok(Out)
}
