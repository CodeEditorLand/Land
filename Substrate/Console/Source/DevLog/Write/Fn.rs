//! # DevLog::Write::Fn: print one tagged development message

/// Print one tagged message. Short mode aliases paths and collapses
/// consecutive identical lines; a disabled tag prints nothing.
pub fn Fn(Tag:&str, Message:&str) {
	if !IsEnabled(Tag) {
		return;
	}

	let TagUpper = Tag.to_uppercase();

	if IsShort() {
		let Aliased = AliasPath(Message);

		let Key = format!("{}:{}", TagUpper, Aliased);

		if match Dedup.lock() {
			Ok(mut State) => {
				if State.LastKey == Key {
					State.Count += 1;

					false
				} else {
					let PrevCount = State.Count;

					let HadPrev = !State.LastKey.is_empty();

					State.LastKey = Key;

					State.Count = 1;

					if HadPrev && PrevCount > 1 {
						Hosted::BestEffort_Stderr!(
							"  (x{})\n",
							PrevCount
						);
					}

					true
				}
			},

			Err(_) => true,
		} {
			Hosted::BestEffort_Stderr!(
				"[DEV:{}] {}\n",
				TagUpper,
				Aliased
			);
		}
	} else {
		Hosted::BestEffort_Stderr!(
			"[DEV:{}] {}\n",
			TagUpper,
			Message
		);
	}
}

use crate::DevLog::{
	Filter::{IsEnabled::Fn as IsEnabled, IsShort::Fn as IsShort},
	Path::AliasPath::Fn as AliasPath,
	State::Dedup::Const as Dedup,
};
