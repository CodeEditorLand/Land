//! # Store::Poll: answer one Element's question against the store
//!
//! ## What this is
//!
//! The behaviour behind every generated `Notice::Poll`: read the artefacts
//! table, compare it with the needs the Element declared, and report readiness.
//!
//! ## Why it exists
//!
//! The macro generates *data* - a name and a list of needs - and this function
//! does the work. Putting the reading inside the macro would inline `redb` at
//! every expansion site, so each Element would need its own `redb` dependency
//! and its own copy of the query. One function, one answer.
//!
//! ## What it refuses
//!
//! - An absent store: refused by name, because "no store" and "no artefacts"
//!   lead to opposite conclusions about whether an Element may proceed.
//! - A row that does not decode: reported, never skipped - a skipped artefact
//!   makes a consumer believe it has everything.
//! - A record whose bytes no longer match its digest: a killed build leaves a
//!   half-written tree while the record still names the previous digest, so a
//!   record is a claim about bytes, and this is where the bytes are checked.

use std::path::Path;

/// One artefact an Element requires.
///
/// Three fields and no more: an empty `Variant` means "any variant", which is
/// how a producer that ships one tree for every flavour satisfies a
/// variant-specific consumer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Need<'a> {

	pub From:&'a str,

	pub Kind:&'a str,

	pub Variant:&'a str,
}

/// What the store says about one Element's needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Readiness {

	/// True when every need is satisfied.
	pub Ready:bool,

	/// The unsatisfied needs, as `producer/kind`, with the constraint when one
	/// was stated - a refusal that names only the kind cannot say what was
	/// wrong.
	pub Waiting:Vec<String>,

	/// How many artefacts the store holds in total.
	pub Published:usize,
}

/// Poll the store for one Element's needs.
pub fn Fn(Store:&Path, Needs:&[Need<'_>]) -> Result<Readiness, String> {

	// One reader for the whole crate: `Poll` decides nothing about the table's
	// shape.
	let Artefacts = crate::Ask::Fn(Store)?;

	let Published = Artefacts.len();

	let mut Waiting:Vec<String> = Vec::new();

	for Each in Needs {
		let Label = if Each.Variant.is_empty() {
			format!("{}/{}", Each.From, Each.Kind)
		} else {
			format!("{}/{} (variant {})", Each.From, Each.Kind, Each.Variant)
		};

		// An artefact matches a need when the producer and kind agree and the
		// variants agree - empty on either side meaning "any".
		let Found = Artefacts.iter().find(|One| {
			One.Element == Each.From
				&& One.Kind == Each.Kind
				&& (Each.Variant.is_empty()
					|| One.Variant.is_empty()
					|| One.Variant == Each.Variant)
		});

		let Some(One) = Found else {
			Waiting.push(Label);

			continue;
		};

		// A record is a claim about bytes, not the bytes themselves. Verify
		// that the address still hashes to the digest that was recorded: a
		// killed build leaves a half-written tree while the record still names
		// the previous digest, and proceeding on it would ship corruption.
		if let Err(Why) = Verify(Store, One) {
			Waiting.push(format!("{Label} ({Why})"));
		}
	}

	Ok(Readiness { Ready:Waiting.is_empty(), Waiting, Published })
}

/// Check that the bytes at one record's address still hash to its digest.
///
/// The stored address is located against the Land root - the same root
/// `Publish` wrote it relative to - so a record can be read from wherever the
/// consumer runs.
fn Verify(Store:&Path, One:&crate::Publish::Published) -> Result<(), String> {

	let Path = crate::Address::Locate(Store, &One.At)?;

	let Actual = crate::Publish::Digest(&Path)
		.map_err(|Why| format!("address unreadable: {Why}"))?;

	if Actual != One.Digest {
		let Short = |Text:&str| -> String { Text.chars().take(12).collect() };

		return Err(format!(
			"digest mismatch: record {}, bytes {}",

			Short(&One.Digest),

			Short(&Actual)
		));
	}

	Ok(())
}
