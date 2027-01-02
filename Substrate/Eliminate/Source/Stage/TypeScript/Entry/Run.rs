//! # Eliminate::Stage::TypeScript::Entry::Run: the guard dispatch shared by `Fn` and `Checked`

/// The pass loop shared by `Fn` and `Checked`.
///
/// One binding per pass: the text is re-parsed before the next binding is
/// located, so an inlined initialiser that names another candidate is never
/// copied stale. The loop runs until no binding is eligible.
pub(in crate::Stage::TypeScript) fn Fn(
	Source: &str,

	FilePath: &str,

	Options: &Options::ContractOptionsRow,

	Validate: Option<crate::Stage::TypeScript::Validator::TypeScriptValidator>,
) -> crate::Contract::Result::ContractResultType<(Option<String>, usize)> {
	Plan(Source, FilePath, Options, Validate, &[])
}

/// The pass loop with denied promoted export names.
///
/// A promoted export named in `Denied` keeps its static import, so a
/// workspace propagation refusal can re-plan one file without that promotion.
pub(in crate::Stage::TypeScript) fn Plan(
	Source: &str,

	FilePath: &str,

	Options: &Options::ContractOptionsRow,

	Validate: Option<crate::Stage::TypeScript::Validator::TypeScriptValidator>,

	Denied: &[String],
) -> crate::Contract::Result::ContractResultType<(Option<String>, usize)> {
	match Validate {
		None => super::Loop::Fn(Source, FilePath, Options, None, Denied),

		Some(Check) => {
			// Type-checking a script is the expensive part of the guard, so the
			// whole inlining runs first and only the final text is compared
			// with the original. When that comparison holds, every candidate
			// the unguarded loop accepted is kept for one pair of checks; when
			// it does not, the per-candidate loop refuses at the last good
			// text, exactly as it always has.
			let (Final, Count) =
				super::Loop::Fn(Source, FilePath, Options, None, Denied)?;

			let Text = match Final {
				Some(Text) => Text,

				None => return Ok((None, 0)),
			};

			let Path = std::path::Path::new(FilePath);

			match (Check(Source, Path), Check(&Text, Path)) {
				(Some(Limit), Some(Candidate)) => {
					let Valid = Candidate.iter().all(|(Code, Count)| {
						*Count <= Limit.get(Code).copied().unwrap_or(0)
					});

					match Valid {
						true => Ok((Some(Text), Count)),

						false => {
							super::Loop::Fn(
								Source,
								FilePath,
								Options,
								Some(Check),
								Denied,
							)
						},
					}
				},

				_ => Ok((Some(Text), Count)),
			}
		},
	}
}

use crate::Contract::Options;
