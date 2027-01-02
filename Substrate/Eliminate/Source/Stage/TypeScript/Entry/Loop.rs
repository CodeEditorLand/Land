//! # Eliminate::Stage::TypeScript::Entry::Loop: the repeat-until-none inlining loop

/// The rewrite loop: one binding inlining, single-return reduction, lazy
/// default import conversion or default-export initialiser inlining per pass
/// until none is eligible. When `Validate` is set, each candidate is checked
/// against the original text and a rewrite that adds an error code the original
/// did not have stops the loop at the last good text.
pub(in crate::Stage::TypeScript) fn Fn(
	Source: &str,

	FilePath: &str,

	Options: &Options::ContractOptionsRow,

	Validate: Option<crate::Stage::TypeScript::Validator::TypeScriptValidator>,

	Denied: &[String],
) -> crate::Contract::Result::ContractResultType<(Option<String>, usize)> {
	let mut Working = Source.to_string();

	let mut Inlined = 0usize;

	let Path = std::path::Path::new(FilePath);

	let mut Baseline: Option<Option<bbtree::unsync::BBTreeMap<String, usize>>> =
		None;

	loop {
		let Next = match super::Pass::Fn(&Working, FilePath, Options)? {
			Some(Next) => Some(Next),

			None => {
				match super::super::Return::Reduce::Fn(&Working, FilePath)? {
					Some(Next) => Some(Next),

					None => {
						match super::super::Import::Lazy::Fn(
							&Working,
							FilePath,
							Options,
							Denied,
						)? {
							Some(Next) => Some(Next),

							None => super::super::Export::Default::Fn(
								&Working, FilePath, Options,
							)?,
						}
					},
				}
			},
		};

		match Next {
			Some(Next) => {
				// The baseline is taken only when a candidate exists: a file
				// with no eligible binding never pays for a type-check.
				let Limit = Baseline.get_or_insert_with(|| {
					Validate.and_then(|Check| Check(&Working, Path))
				});

				let Valid = match &*Limit {
					Some(Limit) => {
						match Validate.and_then(|Check| Check(&Next, Path)) {
							Some(Candidate) => {
								Candidate.iter().all(|(Code, Count)| {
									*Count
										<= Limit.get(Code).copied().unwrap_or(0)
								})
							},

							None => true,
						}
					},

					None => true,
				};

				match Valid {
					true => {
						Working = Next;

						Inlined += 1;
					},

					false => break,
				}
			},

			None => break,
		}
	}

	match Inlined {
		0 => Ok((None, 0)),

		_ => Ok((Some(Working), Inlined)),
	}
}

use crate::Contract::Options;