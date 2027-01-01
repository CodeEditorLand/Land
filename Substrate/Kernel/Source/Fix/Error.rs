//! # Kernel::Fix::Error: a step error, oscillation or pass limit
//!
//! ## Contract
//!
//! - `FixErrorEnum`: `Step(<Fault>)`, `Oscillates { Passes, State }` or
//!   `Unsettled { Passes, State }`.
//!
//! ## Limits
//!
//! - A plain error shape; the driver builds it in `Run::Fn`.

/// A step error, an oscillation, or a pass limit that ended without a fixed
/// point.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FixErrorEnum<State, Fault> {
	/// The step refused; the pass number is not carried.
	Step(Fault),

	/// A state repeated an earlier pass: a cycle, not a fixed point.
	Oscillates {
		/// The pass that repeated an earlier state.
		Passes: usize,

		/// The repeated state.
		State: State,
	},

	/// The passes finished without equality.
	Unsettled {
		/// How many passes ran.
		Passes: usize,

		/// The last state the step returned.
		State: State,
	},
}
