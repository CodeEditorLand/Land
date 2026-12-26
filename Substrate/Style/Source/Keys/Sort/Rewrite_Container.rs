//! # Style::Keys::Sort::Rewrite_Container: rewrite one container
//!
//! ## Contract
//!
//! - `Fn(Source, Container, All) -> String` MUST recursively rewrite each entry
//!   through `Rewrite_Range::Fn`, then reorder the entry texts among the
//!   existing slots.
//!
//! ## Limits
//!
//! - Keeps every separator in its original slot.

/// Rewrite one container: recursively rewrite each entry, then reorder the
/// entry texts among the existing slots.
pub fn Fn(
	Source:&str,

	Container:&Container::Struct,

	All:&[Container::Struct],
) -> String {

	let Count = Container.Entries.len();

	let mut Texts:Vec<(String, String)> = Vec::with_capacity(Count);

	for Each in &Container.Entries {
		let Text = super::Rewrite_Range::Fn(Source, Each.Start, Each.End, All);

		Texts.push((Each.Key.clone(), Text));
	}

	let mut Order:Vec<usize> = (0..Count).collect();

	Order.sort_by(|Left, Right| Texts[*Left].0.cmp(&Texts[*Right].0));

	let mut Out = Hosted::Text::Builder::Struct::New();

	for Slot in 0..Count {
		Out.Text(&Texts[Order[Slot]].1);

		match Slot + 1 < Count {
			true => {
				Out.Text(
					Source
						.get(
							Container.Entries[Slot].End
								..Container.Entries[Slot + 1].Start,
						)
						.unwrap_or(""),
				);
			},

			false => {},
		}
	}

	Out.Finish()
}

use super::super::Container;
