//! # Kernel::Fix: the bounded fixed-point driver
//!
//! ## Contract
//!
//! - `Fix(<Initial>, <Max_Passes>, <Step>) -> (<State>, <Pass>)`: calls
//!   `<Step>(<State>, <Pass>)` until the returned state equals the previous
//!   state (fixed point) or `<Max_Passes>` passes run; returns the settled
//!   state and the pass where equality held.
//! - `MUST` return `Fix_Error::Step(<Fault>)` on the first step error.
//! - `MUST` return `Fix_Error::Oscillates { Passes, State }` when a state
//!   repeats an earlier pass (a cycle, not a fixed point).
//! - `MUST` return `Fix_Error::Unsettled { Passes, State }` when `<Max_Passes>`
//!   passes finish without equality or repetition.
//! - `<Max_Passes>` of `0` returns `Unsettled` with `Passes: 0`.
//!
//! ## Limits
//!
//! - Equality is `PartialEq` on `<State>`; the driver does not hash or
//!   canonicalise.
//! - No side effects: `<Step>` owns I/O and writes; the driver only sequences
//!   passes and counts them.
//! - Not every fold is a fixed point: `Connective::Fold` and `Lexical::Folder`
//!   are single-pass folds and do not use this driver.

use crate::Group::Group;

/// A step error, an oscillation, or a pass limit that ended without a fixed
/// point.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fix_Error<State, Fault> {

	/// The step refused; the pass number is not carried.
	Step(Fault),

	/// A state repeated an earlier pass: a cycle, not a fixed point.
	Oscillates {
		/// The pass that repeated an earlier state.
		Passes:usize,

		/// The repeated state.
		State:State,
	},

	/// The passes finished without equality.
	Unsettled {
		/// How many passes ran.
		Passes:usize,

		/// The last state the step returned.
		State:State,
	},
}

/// Run `Step` from `Initial` until it returns a state equal to the previous
/// one (fixed point), repeats an earlier state (oscillation), or `Max_Passes`
/// passes run.
pub fn Fix<State:Clone + PartialEq, Fault>(
	Initial:State,

	Max_Passes:usize,

	mut Step:impl FnMut(&State, usize) -> Result<State, Fault>,
) -> Result<(State, usize), Fix_Error<State, Fault>> {

	let mut Current = Initial;

	let mut Seen:Group<State> = Group::New(vec![Current.clone()]);

	for Pass in 1..=Max_Passes {
		let Next = Step(&Current, Pass).map_err(Fix_Error::Step)?;

		if Next == Current {
			return Ok((Next, Pass));
		}

		if Seen.Contains(&Next) {
			return Err(Fix_Error::Oscillates { Passes:Pass, State:Next });
		}

		Seen.Push(Next.clone());

		Current = Next;
	}

	Err(Fix_Error::Unsettled { Passes:Max_Passes, State:Current })
}
