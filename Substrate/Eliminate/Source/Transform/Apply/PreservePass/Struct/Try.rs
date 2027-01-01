//! # Eliminate::Transform::Apply::PreservePass::Struct::Try: edit one eligible binding

impl<'a> ApplyPreservePass<'a> {
	/// Build and apply the two edits for one eligible binding, or refuse it.
	pub(super) fn Try(
		&self,

		Block: &syn::Block,

		Each: &Eligible::DecideEligible,
	) -> Option<String> {
		let Found = Find::Fn::Fn(
			Block.stmts.get(Each.Candidate.StmtIndex + 1 + Each.Site)?,
			&Each.Candidate.Identifier,
			&Each.Candidate.Initializer,
		)?;

		let (LetStart, LetEnd) = Span::Tokens::Fn(
			Block.stmts.get(Each.Candidate.StmtIndex)?,
			self.Working,
		)?;

		// A comment block on the lines directly above the binding belongs to
		// it: without `InlineComments` the binding is kept, with it the block
		// is carried to the use site below.
		let Leading = super::super::Leading::Fn(self.Working, LetStart);

		match Leading {
			Some(_) => {
				match self.Options.Body.InlineComments {
					true => {},

					false => return None,
				}
			},

			None => {},
		}

		let (UseStart, UseEnd) = Span::Fn(Found.Span, self.Working)?;

		let (InitStart, InitEnd) =
			Span::Tokens::Fn(&Each.Candidate.Initializer, self.Working)?;

		// A comment inside the declaration outside the carried initialiser
		// would be deleted with the line: keep the binding unless the caller
		// opted into dropping comments.
		let Head = self.Working.get(LetStart..InitStart).unwrap_or("");

		let Tail = self.Working.get(InitEnd..LetEnd).unwrap_or("");

		match !self.Options.Body.InlineComments
			&& (Head.contains("//")
				|| Head.contains("/*")
				|| Tail.contains("//")
				|| Tail.contains("/*"))
		{
			true => return None,

			false => {},
		}

		let InitText = self.Working.get(InitStart..InitEnd)?;

		let Replacement = match Found.Literal {
			true => {
				let Literal = self.Working.get(UseStart..UseEnd)?.to_string();

				Literal
					.replace(
						&format!("{{{}}}", Each.Candidate.Identifier),
						&format!("{{{InitText}}}"),
					)
					.replace(
						&format!("{{{}:", Each.Candidate.Identifier),
						&format!("{{{InitText}:"),
					)
			},

			false => {
				// A typed binding keeps its annotation in a typed block so
				// inference at the use site resolves the same way.
				let Core = match &Each.Candidate.Type {
					Some(Type) => {
						let (TypeStart, TypeEnd) =
							Span::Tokens::Fn(Type, self.Working)?;

						let TypeText = self.Working.get(TypeStart..TypeEnd)?;

						let Block = format!(
							"{{ let Eliminated: {TypeText} = {InitText}; \
							 Eliminated }}"
						);

						match Found.Operand {
							true => format!("({Block})"),

							false => Block,
						}
					},

					None => {
						match Found.Wrap {
							true => format!("({InitText})"),

							false => InitText.to_string(),
						}
					},
				};

				match Found.Shorthand {
					true => {
						format!("{}: {}", Each.Candidate.Identifier, Core)
					},

					false => Core,
				}
			},
		};

		let UseEdit = Edit::LocateEdit {
			End: UseEnd,

			Expected: self.Working.get(UseStart..UseEnd)?.to_string(),

			Replacement,

			Start: UseStart,
		};

		let (DeleteStart, DeleteEnd) =
			Span::Delete::Fn(LetStart, LetEnd, self.Working);

		let mut Edits = vec![
			UseEdit,
			Edit::LocateEdit {
				End: DeleteEnd,

				Expected: self.Working.get(DeleteStart..DeleteEnd)?.to_string(),

				Replacement: String::new(),

				Start: DeleteStart,
			},
		];

		if let Some((BlockStart, BlockEnd)) = Leading {
			match self.Options.Body.InlineComments {
				true => {
					let CommentText =
						self.Working.get(BlockStart..BlockEnd)?.to_string();

					let UseLine = self
						.Working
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

		Edit::Fn::Fn(self.Working, &Edits)
	}
}

use crate::Transform::{
	Decide::Eligible,
	Locate::{Edit, Find, Span},
};
use super::ApplyPreservePass;
