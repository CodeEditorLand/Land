//! # Style::Keys::Sort::Rewrite_Container: rewrite one container
//!
//! ## Contract
//!
//! - `Fn(Source, Container, All) -> String` MUST recursively rewrite each entry
//!   through `Rewrite_Range::Fn`, then reorder the entry texts among the
//!   existing slots while keeping each entry's trailing comment with its key.
//!
//! ## Limits
//!
//! - Keeps every separator in its original slot; a trailing line comment that
//!   lands in an inline slot inserts a line break before the next entry.

/// Rewrite one container: recursively rewrite each entry, then reorder the
/// entry texts among the existing slots.
pub fn Fn(
	Source: &str,

	Container: &Object_Literal::KeysObject_Literal,

	All: &[Object_Literal::KeysObject_Literal],
) -> String {
	let Count = Container.Entries.len();

	let mut Texts: Vec<(String, String, bool)> = Vec::with_capacity(Count);

	for Each in &Container.Entries {
		let mut Text =
			super::Rewrite_Range::Fn(Source, Each.Start, Each.End, All);

		let Has_Comment = Each.Comment.is_some();

		if let Some((Begin, Finish)) = Each.Comment {
			let Between = Source.get(Each.End..Begin).unwrap_or("");

			match Between.contains(',') {
				true => {},

				false => Text.push(','),
			}

			Text.push_str(Between);

			Text.push_str(Source.get(Begin..Finish).unwrap_or(""));
		}

		Texts.push((Each.Key.clone(), Text, Has_Comment));
	}

	let mut Order: Vec<usize> = (0..Count).collect();

	Order.sort_by(|Left, Right| Texts[*Left].0.cmp(&Texts[*Right].0));

	let Last = &Container.Entries[Count - 1];

	let Trailing_Comma = match Last.Comment {
		Some(_) => false,

		None => {
			let mut At = Last.End;

			while Source
				.as_bytes()
				.get(At)
				.is_some_and(|Byte| *Byte == b' ' || *Byte == b'\t')
			{
				At += 1;
			}

			Source.as_bytes().get(At) == Some(&b',')
		},
	};

	let mut Out = Hosted::Text::Builder::TextBuilderRow::New();

	for Slot in 0..Count {
		let Chosen = Order[Slot];

		let (_, Text, Has_Comment) = &Texts[Chosen];

		Out.Text(Text);

		match Slot + 1 < Count {
			true => {
				let Original = &Container.Entries[Slot];

				let mut Separator = match Original.Comment {
					Some((Begin, Finish)) => {
						let Head =
							Source.get(Original.End..Begin).unwrap_or("");

						let Tail = Source
							.get(Finish..Container.Entries[Slot + 1].Start)
							.unwrap_or("");

						let mut Each = Head.to_string();

						match Tail.starts_with('\n') {
							true => {
								while Each.ends_with(' ')
									|| Each.ends_with('\t')
								{
									Each.pop();
								}
							},

							false => {},
						}

						Each.push_str(Tail);

						Each
					},

					None => {
						Source
							.get(
								Original.End..Container.Entries[Slot + 1].Start,
							)
							.unwrap_or("")
							.to_string()
					},
				};

				if *Has_Comment {
					if let Some(Index) = Separator.find(',') {
						Separator.remove(Index);
					}

					let Is_Line = match Container.Entries[Chosen].Comment {
						Some((Begin, Finish)) => {
							Source
								.get(Begin..Finish)
								.unwrap_or("")
								.starts_with("//")
						},

						None => false,
					};

					match Is_Line && !Separator.contains('\n') {
						true => {
							Separator.insert(0, '\n');
						},

						false => {},
					}
				}

				Out.Text(&Separator);
			},

			false => {
				if Trailing_Comma && !*Has_Comment {
					Out.Text(",");
				}
			},
		}
	}

	Out.Finish()
}

use super::super::Object_Literal;
