//! # LibraryStore::Transition::Derive: candidate transitions from state families and
//! events
//!
//! ## Contract
//!
//! - `Candidates(Store, Family)` MUST read one `StateFamily` and same-module
//!   `Event` rows and emit candidate transitions `{ From, Event, To, Guard }`
//!   targetless (`To: "Any"`), guarded by event name.
//! - An unknown family name MUST be refused; a family with no events in its
//!   module MUST yield an empty list, never a guess.
//!
//! ## Limits
//!
//! - Derived on demand; the authored `Machine` table is not rewritten by this
//!   pass.
//! - Pure read of two tables.

use std::path::Path;

/// One candidate transition.
pub struct Row {

	pub From:String,

	pub Event:String,

	pub To:String,

	pub Guard:String,
}

/// Derive the candidate transitions of one state family.
pub fn Candidates(Store:&Path, Family:&str) -> Result<Vec<Row>, String> {

	let Families = crate::StateFamily::Read(Store)?;

	let Families:Vec<&crate::StateFamily::Type> =
		Families.iter().filter(|Each| Each.Name == Family).collect();

	if Families.is_empty() {
		return Err(format!("transitions: state family `{Family}` is absent"));
	}

	let Events = S!(crate::Event::Read(Store) |> Default);

	let mut Out = Vec::new();

	for One in Families {
		for Event in Events.iter().filter(|Each| Each.Module == One.Module) {
			for From in &One.Members {
				Out.push(Row {
					Event:Event.Name.clone(),

					From:From.clone(),

					Guard:Event.Name.clone(),

					To:String::from("Any"),
				});
			}
		}
	}

	Ok(Out)
}
