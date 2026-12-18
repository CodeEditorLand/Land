//! # Store::Cascade: the reducer fixed point
//!
//! ## Contract
//!
//! - `Order(<Store>) -> Vec<String>`: every `Kind: Reduce` reducer (except
//!   `Cascade::Run`) in dependency order derived from `Reducer` `Reads`/
//!   `Writes`; ties break by `Reducer::Defaults()` order, then id.
//! - `Run(<Store>) -> Vec<String>`: runs each pass through `Kernel::Fix::Fix`
//!   with at most 4 passes; MUST return the steps that appended rows, and MUST
//!   return an empty list when the store is already at the fixed point.
//! - MUST refuse a cycle in the reducer graph with `Order` naming the cycle.
//! - MUST refuse a runaway after 4 passes naming the steps
//!   (`Kernel::Fix::Fix_Error::Unsettled`).
//! - MUST return any reducer error with its step name.
//!
//! ## Limits
//!
//! - Order is a property of the declared `Reducer` table, not a literal list; a
//!   new reducer joins by declaring its `Reads` and `Writes`.
//! - `After` edges run in their own transactions after commit; a failing
//!   `After` target does not roll the source step back.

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
	let Result = ::Kernel::Fix::Fix(Vec::new(), 4, |Steps, _Pass| {
		let mut Next = Steps.clone();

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
				Next.push(format!("{Id} #{After}"));
			}
		}

		Ok(Next)
	});

	match Result {
		Ok((Steps, _Pass)) => Ok(Steps),

		Err(::Kernel::Fix::Fix_Error::Step(Why)) => Err(Why),

		Err(::Kernel::Fix::Fix_Error::Oscillates { Passes, State }) => {
			Err(format!("cascade oscillated in {Passes} passes: {State:?}"))
		},

		Err(::Kernel::Fix::Fix_Error::Unsettled { Passes, State }) => {
			Err(format!("cascade did not settle in {Passes} passes: {State:?}"))
		},
	}
}
