//! # LibraryStore::Flow::Cascade::Run: the reducer fixed point
//!
//! ## Contract
//!
//! - `Order(<Store>) -> Vec<String>`: every `Kind: Reduce` reducer (except
//!   `Cascade::Run`) in dependency order derived from `Reducer` `Reads`/
//!   `Writes`; ties break by `Reducer::Defaults()` order, then id.
//! - `Fn(<Store>) -> Vec<String>`: runs each pass through
//!   `Kernel::Fix::Run::Fn` with at most 4 passes; MUST return the steps that
//!   appended rows, and MUST return an empty list when the store is already at
//!   the fixed point.
//! - MUST refuse a cycle in the reducer graph with `Order` naming the cycle.
//! - MUST refuse a runaway after 4 passes naming the steps
//!   (`Kernel::Fix::Error::Enum::Unsettled`).
//! - MUST return any reducer error with its step name.
//!
//! ## Limits
//!
//! - Driver: `Kernel::Fix::Run::Fn`; law: idempotent and bounded; gate:
//!   `Result` on `Oscillates`/`Unsettled`/`Step`.
//! - Order is a property of the declared `Reducer` table, not a literal list; a
//!   new reducer joins by declaring its `Reads` and `Writes`.
//! - `After` edges run in their own transactions after commit; a failing
//!   `After` target does not roll the source step back.

#[path = "Run/Order.rs"]
pub mod Order;

/// Run the cascade until a pass appends nothing; returns the steps that
/// changed.
pub fn Fn(Store:&Path) -> Result<Vec<String>, String> {

	let Result = Kernel::Fix::Run::Fn(Vec::new(), 4, |Steps, _Pass| {
		let mut Next = Steps.clone();

		for ID in Order::Fn(Store)? {
			let Before = crate::Flow::Reduction::Latest::Fn(Store, &ID)?;

			// A reducer and its `Before`/`Compose` edges share one transaction:
			// the edges are part of the unit, so a failing edge rolls the whole
			// step back.
			let Ran = crate::Foundation::Family::Txn::Fn(Store, || {
				for Each in
					crate::Flow::Connection::Of_Kind::Fn(Store, &ID, "Before")?
				{
					crate::Flow::Reducer::Run(Store, &Each.To)?;
				}

				let Outcome = crate::Flow::Reducer::Run(Store, &ID)?;

				for Each in
					crate::Flow::Connection::Of_Kind::Fn(Store, &ID, "Compose")?
				{
					crate::Flow::Reducer::Run(Store, &Each.To)?;
				}

				Ok(Outcome)
			})?;

			let _ = Ran;

			// `After` edges run once the step's transaction has committed:
			// each target is its own transaction, so a failing `After` target
			// does not roll the source step back.
			for Each in
				crate::Flow::Connection::Of_Kind::Fn(Store, &ID, "After")?
			{
				crate::Flow::Reducer::Run(Store, &Each.To)?;
			}

			let After = crate::Flow::Reduction::Latest::Fn(Store, &ID)?;

			if After > Before {
				Next.push(format!("{ID} #{After}"));
			}
		}

		Ok(Next)
	});

	match Result {
		Ok((Steps, _Pass)) => Ok(Steps),

		Err(Kernel::Fix::Error::FixErrorEnum::Step(Why)) => Err(Why),

		Err(Kernel::Fix::Error::FixErrorEnum::Oscillates { Passes, State }) => {
			Err(format!("cascade oscillated in {Passes} passes: {State:?}"))
		},

		Err(Kernel::Fix::Error::FixErrorEnum::Unsettled { Passes, State }) => {
			Err(format!("cascade did not settle in {Passes} passes: {State:?}"))
		},
	}
}

use std::path::Path;
