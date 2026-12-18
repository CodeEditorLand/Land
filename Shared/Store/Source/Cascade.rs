//! # Store::Cascade: the reducer fixed point
//!
//! ## What this is
//!
//! One driver that runs the `Kind: Reduce` reducers in dependency order -
//! derived from the `Reducer` table's `Reads`/`Writes`, not a literal list -
//! until a whole pass appends no new `Reduction` row. Each appended row is
//! named in the returned step list; an already-consistent store returns an
//! empty list (fixed point).
//!
//! ## Why it exists
//!
//! Running one reducer by hand leaves the next one stale until someone
//! remembers to run it. The cascade is the subscription the journal implies: a
//! reduction is the event, the next reducer is the subscriber, the fixed point
//! is the quiet state. The order is a property of the declared graph, so a new
//! reducer joins the cascade by declaring its `Reads` and `Writes` - no edit
//! here.
//!
//! ## What it refuses
//!
//! - A cycle in the reducer graph: `Order` names the reducers in the cycle.
//! - A runaway: at most four passes; the fifth returns an error naming the
//!   loop.
//! - A silent failure: any reducer error is returned with its step name.

use std::path::Path;

/// The reducers the cascade drives, in dependency order: every `Kind: Reduce`
/// reducer (except this driver itself), ordered so a reducer runs after the
/// reducers whose writes it reads. Ties break by the declaration order in
/// `Reducer::Defaults()`, then by id.
pub fn Order(Store:&Path) -> Result<Vec<String>, String> {
	let Stored = S!(crate::Reducer::Read(Store) |> Default);

	let Rows =
		if Stored.is_empty() { crate::Reducer::Defaults() } else { Stored };

	let Defaults = crate::Reducer::Defaults();

	let Rank = |Id:&str| {
		S!(Or(Defaults.iter().position(|Each| Each.Id == Id), usize::MAX))
	};

	let mut Remaining:Vec<&crate::Reducer::Type> = Rows
		.iter()
		.filter(|Each| Each.Kind == "Reduce" && Each.Id != "Cascade::Run")
		.collect();

	let mut Out:Vec<String> = Vec::new();

	while !Remaining.is_empty() {
		let mut Ready:Vec<&crate::Reducer::Type> = Remaining
			.iter()
			.copied()
			.filter(|Each| {
				!Remaining.iter().any(|Other| {
					Other.Id != Each.Id
						&& Other
							.Writes
							.iter()
							.any(|Write| Each.Reads.contains(Write))
				})
			})
			.collect();

		if Ready.is_empty() {
			let Ids:Vec<String> =
				Remaining.iter().map(|Each| Each.Id.clone()).collect();

			return Err(format!(
				"reducer graph has a cycle among: {}",
				Ids.join(", ")
			));
		}

		Ready.sort_by(|A, B| {
			Rank(&A.Id).cmp(&Rank(&B.Id)).then_with(|| A.Id.cmp(&B.Id))
		});

		let Next = Ready[0];

		Out.push(Next.Id.clone());

		Remaining.retain(|Each| Each.Id != Next.Id);
	}

	Ok(Out)
}

/// Run the cascade until a pass appends nothing; returns the steps that
/// changed.
pub fn Run(Store:&Path) -> Result<Vec<String>, String> {
	let mut Steps:Vec<String> = Vec::new();

	for Pass in 1..=4 {
		let mut Changed = false;

		for Id in Order(Store)? {
			let Before = crate::Reduction::Latest(Store, &Id)?;

			// A reducer and its `Before`/`Compose` edges share one transaction:
			// the edges are part of the unit, so a failing edge rolls the whole
			// step back.
			let Ran = crate::Family::Txn(Store, || {
				for Each in crate::Connection::Of_Kind(Store, &Id, "Before")? {
					crate::Reducer::Run(Store, &Each.To)?;
				}

				let Outcome = crate::Reducer::Run(Store, &Id)?;

				for Each in crate::Connection::Of_Kind(Store, &Id, "Compose")? {
					crate::Reducer::Run(Store, &Each.To)?;
				}

				Ok(Outcome)
			})?;

			let _ = Ran;

			// `After` edges run once the step's transaction has committed:
			// each target is its own transaction, so a failing `After` target
			// does not roll the source step back.
			for Each in crate::Connection::Of_Kind(Store, &Id, "After")? {
				crate::Reducer::Run(Store, &Each.To)?;
			}

			let After = crate::Reduction::Latest(Store, &Id)?;

			if After > Before {
				Steps.push(format!("{Id} #{After}"));

				Changed = true;
			}
		}

		if !Changed {
			return Ok(Steps);
		}

		if Pass == 4 {
			return Err(format!(
				"cascade did not reach a fixed point in 4 passes: {Steps:?}"
			));
		}
	}

	Ok(Steps)
}
