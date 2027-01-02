//! # Hosted::ExtensionCompatibility::Range::Parse::Range_Alternative: expand one || alternative into primitive comparisons

pub(in crate::ExtensionCompatibility::Range) fn Fn(Text: &str) -> Option<Vec<Prim>> {
	let Tokens: Vec<&str> = Text.split_whitespace().collect();

	let mut Prims: Vec<Prim> = Vec::new();

	let mut Index = 0usize;

	while Index < Tokens.len() {
		let Token = Tokens[Index];

		if Index + 2 < Tokens.len() && Tokens[Index + 1] == "-" {
			let Lower = Range_Components(Token)?;

			let Upper = Range_Components(Tokens[Index + 2])?;

			Range_Expand(">=", &Lower, &mut Prims)?;

			let Major = Upper.first().copied().flatten()?;

			let Minor = Upper.get(1).copied().flatten();

			let Patch = Upper.get(2).copied().flatten();

			let Base = Range_Version {
				Major,

				Minor: Minor.unwrap_or(0),

				Patch: Patch.unwrap_or(0),
			};

			match (Minor, Patch) {
				(_, Some(_)) => {
					Prims.push(Prim::Le(Base));
				},

				(Some(_), None) => {
					Prims.push(Prim::Lt(Range_Version {
						Major,

						Minor: Minor.unwrap_or(0).saturating_add(1),

						Patch: 0,
					}));
				},

				(None, None) => {
					Prims.push(Prim::Lt(Range_Version {
						Major: Major.saturating_add(1),

						Minor: 0,

						Patch: 0,
					}));
				},
			}

			Index += 3;

			continue;
		}

		let (Op, Version_Text) = Range_Split_Op(Token);

		let (Op, Version_Text) = match Version_Text.is_empty() {
			true => {
				Index += 1;

				(Op, *Tokens.get(Index)?)
			},

			false => (Op, Version_Text),
		};

		Range_Expand(Op, &Range_Components(Version_Text)?, &mut Prims)?;

		Index += 1;
	}

	Some(Prims)
}

use super::Prim::Enum as Prim;
use super::Range_Components::Fn as Range_Components;
use super::Range_Expand::Fn as Range_Expand;
use super::Range_Split_Op::Fn as Range_Split_Op;
use super::Range_Version::Struct as Range_Version;
