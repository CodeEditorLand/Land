//! # LibraryStore::Round::Advance: one step of the fixed-point round loop
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> <Round>`: `Input` MUST cover every family's table content
//!   digest (`Family::Table_Digest`), excluding `Round` and `Commitlog` because
//!   they record the round itself; `State` MUST cover `Input` and every
//!   remaining family's row count; `Settled` MUST be true iff `State` equals
//!   the previous round's `State`.
//! - The row MUST count from 1 and MUST be appended and returned; a round
//!   without an input digest or a state hash is refused at write.
//!
//! ## Limits
//!
//! - A first round has no previous state, so `Settled` is false; the second
//!   round with unchanged content settles.
//! - An absent store is refused by `Read`; write a row first to create it.
//! - Cohesive step: reads every family digest and row count, appends one row.

/// Run one round over the current store: the input digest covers every
/// family's table content digest (excluding `Round` and `Commitlog`, which
/// record the round itself), the state hash covers the input and every
/// remaining family's row count; the row is appended and returned. `Settled`
/// is true when the state hash equals the previous round's (the fixed point
/// was reached).
pub fn Fn(Store:&std::path::Path) -> Result<crate::Round::Type, String> {

	let Existing = crate::Round::Read(Store)?;

	let Previous = Existing.last().cloned();

	let Round = S!(Or_Map(Previous.as_ref(), |Each| Each.Round + 1, 1));

	// Table that records the round itself is excluded from both digests: the
	// Round row and the Commitlog entry written by this very transaction, or
	// the fixed point could never be reached.
	let mut Table:Vec<(String, String)> = Vec::new();

	for Each in crate::Family::All() {
		if Each.Name == "Round" || Each.Name == "Commitlog" {
			continue;
		}

		let Digest = if Store.is_file() {
			crate::Family::Table_Digest(Store, Each.Name)?
		} else {
			String::new()
		};

		Table.push((Each.Name.to_string(), Digest));
	}

	Table.sort_by(|A, B| A.0.cmp(&B.0));

	let Table_Text = Table
		.iter()
		.map(|(Name, Digest)| format!("{Name}={Digest}"))
		.collect::<Vec<_>>()
		.join(";");

	let Input = Projective::File::Digest_Of(&Table_Text);

	let Counts = crate::Family::All()
		.iter()
		.filter(|Each| Each.Name != "Round" && Each.Name != "Commitlog")
		.map(|Each| format!("{}={}", Each.Name, S!(Or((Each.Count)(Store), 0))))
		.collect::<Vec<_>>()
		.join(";");

	let State = Operational::Seal::Digest(&[Input.as_str(), Counts.as_str()]);

	let Settled =
		S!(Or_Map(Previous.as_ref(), |Each| Each.State == State, false));

	let Row = crate::Round::Type { Input, Round, Settled, State };

	let mut Rows = Existing;

	Rows.push(Row.clone());

	crate::Round::Write(Store, &Rows)?;

	Ok(Row)
}
