//! # DevLog::Write::FlushDedup: flush the pending duplicate count

use crate::DevLog::State::Dedup::Const as Dedup;

/// Flush the pending duplicate count when one is held.
pub fn Fn() {
	match Dedup.lock() {
		Ok(mut State) => {
			if State.Count > 1 {
				eprintln!("  (x{})", State.Count);
			}

			State.LastKey.clear();

			State.Count = 0;
		},

		Err(_) => {},
	}
}
