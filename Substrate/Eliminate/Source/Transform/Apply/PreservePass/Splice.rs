//! # Eliminate::Transform::Apply::PreservePass::Splice: build the two edits

/// Build and apply the two edits for the located read and the const item.
pub(super) fn Fn(
	Working: &str,

	Const: &syn::ItemConst,

	Name: &str,

	Found: &Find::LocateFind,

	Leading: Option<(usize, usize)>,

	InlineComments: bool,
) -> Option<String> {
	let (UseStart, UseEnd) = Span::Fn(Found.Span, Working)?;

	let (InitStart, InitEnd) = Span::Tokens::Fn(&Const.expr, Working)?;

	let InitText = Working.get(InitStart..InitEnd)?;

	let (TypeStart, TypeEnd) = Span::Tokens::Fn(&Const.ty, Working)?;

	let TypeText = Working.get(TypeStart..TypeEnd)?;

	let Block =
		format!("{{ let Eliminated: {TypeText} = {InitText}; Eliminated }}");

	let Core = match Found.Operand {
		true => format!("({Block})"),

		false => Block,
	};

	let Replacement = match Found.Literal {
		true => {
			let Literal = Working.get(UseStart..UseEnd)?.to_string();

			Literal
				.replace(&format!("{{{Name}}}"), &format!("{{{InitText}}}"))
				.replace(&format!("{{{Name}:"), &format!("{{{InitText}:"))
		},

		false => {
			match Found.Shorthand {
				true => format!("{Name}: {Core}"),

				false => Core,
			}
		},
	};

	let UseEdit = Edit::LocateEdit {
		End: UseEnd,

		Expected: Working.get(UseStart..UseEnd)?.to_string(),

		Replacement,

		Start: UseStart,
	};

	let (ItemStart, ItemEnd) = Span::Tokens::Fn(Const, Working)?;

	let (DeleteStart, DeleteEnd) =
		Span::Delete::Fn(ItemStart, ItemEnd, Working);

	// A comment inside the declaration outside the carried expression would
	// be deleted with the item.
	let Head = Working.get(ItemStart..InitStart).unwrap_or("");

	let Tail = Working.get(InitEnd..ItemEnd).unwrap_or("");

	match !InlineComments
		&& (Head.contains("//")
			|| Head.contains("/*")
			|| Tail.contains("//")
			|| Tail.contains("/*"))
	{
		true => return None,

		false => {},
	}

	let mut Edits = vec![
		UseEdit,
		Edit::LocateEdit {
			End: DeleteEnd,

			Expected: Working.get(DeleteStart..DeleteEnd)?.to_string(),

			Replacement: String::new(),

			Start: DeleteStart,
		},
	];

	if let Some((BlockStart, BlockEnd)) = Leading {
		match InlineComments {
			true => {
				let CommentText =
					Working.get(BlockStart..BlockEnd)?.to_string();

				let UseLine = Working
					.get(..UseStart)?
					.rfind('\n')
					.map(|Index| Index + 1)
					.unwrap_or(0);

				Edits.push(Edit::LocateEdit {
					Start: BlockStart,

					End: BlockEnd,

					Expected: CommentText.clone(),

					Replacement: String::new(),
				});

				Edits.push(Edit::LocateEdit {
					Start: UseLine,

					End: UseLine,

					Expected: String::new(),

					Replacement: CommentText,
				});
			},

			false => {},
		}
	}

	Edit::Fn::Fn(Working, &Edits)
}

use crate::Transform::Locate::{Edit, Find, Span};
