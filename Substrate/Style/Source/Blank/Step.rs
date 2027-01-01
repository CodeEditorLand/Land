//! # Style::Blank::Step: apply one line's deltas to the depth state
//!
//! ## Contract
//!
//! - `Fn(State:&mut State::BlankStateRow, Scan:&Scan::BlankScan)` MUST apply
//!   one line's deltas to the depth state, recording the brace depth at each
//!   open parenthesis before the line's own brace delta.
//!
//! ## Limits
//!
//! - Clamps depths at zero.

/// Apply one line's deltas to the depth state.
///
/// The stack records the brace depth at each open parenthesis, so a comma
/// or a closer can ask how deep the enclosing call is. The push happens
/// before the line's own brace delta is applied, which is what makes the
/// relative depth of a `{` opened by the same line zero.
pub fn Fn(
	State: &mut super::State::BlankStateRow,

	Scan: &super::Scan::BlankScan,
) {
	let Close = max(0, -Scan.Paren);

	for _ in 0..Close {
		State.Stack.pop();
	}

	let Open = max(0, Scan.Paren);

	for _ in 0..Open {
		State.Stack.push(State.Brace);
	}

	State.Paren = max(0, State.Paren + Scan.Paren);

	State.Brace = max(0, State.Brace + Scan.Brace);
}

use std::cmp::max;
