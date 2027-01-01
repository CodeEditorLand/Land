//! # Kernel::Fix::Run: the bounded fixed-point driver
//!
//! ## Contract
//!
//! - `Fn(<Initial>, <Max_Passes>, <Step>) -> (<State>, <Pass>)`: calls
//!   `<Step>(<State>, <Pass>)` until the returned state equals the previous
//!   state (fixed point) or `<Max_Passes>` passes run; returns the settled
//!   state and the pass where equality held.
//! - `MUST` return `Error::FixErrorEnum::Step(<Fault>)` on the first step
//!   error.
//! - `MUST` return `Error::FixErrorEnum::Oscillates { Passes, State }` when a
//!   state repeats an earlier pass (a cycle, not a fixed point).
//! - `MUST` return `Error::FixErrorEnum::Unsettled { Passes, State }` when
//!   `<Max_Passes>` passes finish without equality or repetition.
//! - `<Max_Passes>` of `0` returns `Unsettled` with `Passes: 0`.
//!
//! ## Limits
//!
//! - Equality is `PartialEq` on `<State>`; the driver does not hash or
//!   canonicalise.
//! - No side effects: `<Step>` owns I/O and writes; the driver only sequences
//!   passes and counts them.

/// Run `Step` from `Initial` until it returns a state equal to the previous
/// one (fixed point), repeats an earlier state (oscillation), or `Max_Passes`
/// passes run.
pub fn Fn<State: Clone + PartialEq, Fault>(
	Initial: State,

	Max_Passes: usize,

	mut Step: impl FnMut(&State, usize) -> Result<State, Fault>,
) -> Result<(State, usize), super::Error::FixErrorEnum<State, Fault>> {
	let mut Current = Initial;

	let mut Seen: Group<State> = Group::New(vec![Current.clone()]);

	for Pass in 1..=Max_Passes {
		let Next =
			Step(&Current, Pass).map_err(super::Error::FixErrorEnum::Step)?;

		if Next == Current {
			return Ok((Next, Pass));
		}

		if Seen.Contains(&Next) {
			return Err(super::Error::FixErrorEnum::Oscillates {
				Passes: Pass,
				State: Next,
			});
		}

		Seen.Push(Next.clone());

		Current = Next;
	}

	Err(super::Error::FixErrorEnum::Unsettled {
		Passes: Max_Passes,
		State: Current,
	})
}

use crate::Group::KernelGroup as Group;
