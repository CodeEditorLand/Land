//! # Hosted::Derivation::Drift::Input::Verify_Inputs_With: verify declared input rows with a caller-supplied digest resolver

/// `Verify_Inputs` with a caller-supplied digest resolver for rows whose
/// digest convention is owned by the generator instead of
/// `Hosted::Digest::Tree`; it has the same shape as
/// `Verify_Certificate_With`.
pub fn Fn<F>(
	Root: &Path,

	Inputs: &[DigestRow],

	Regen: &str,

	Resolve: F,
) -> Vec<Finding>
where
	F: Fn(&DigestRow, &Path) -> Option<Result<(String, u64), String>> + Sync, {
	let mut Findings: Vec<Finding> = Vec::new();

	// Each row's digest verification reads only its own declared input, so the
	// rows verify concurrently and fold below; findings are sorted and
	// deduplicated after the fold.
	let Check_Row = |Row: &DigestRow| -> Vec<Finding> {
		let mut Local: Vec<Finding> = Vec::new();

		match Row.Kind.as_str() {
			"Symbolic" => {},

			"Missing" => {
				let At = Root.join(crate::Certificate::Row_State::Row_Path(Row));

				if At.exists() {
					Local.push(Finding::New(
						Kind::ExtraInput,
						Row.Path.clone(),
						format!(
							"input `{}` was recorded missing but now exists; \
							 regenerate with: {Regen}",
							Row.Path
						),
						Regen,
					));
				}
			},

			"File" | "Section" | "Directory" | "Glob" => {
				let Current = match Resolve(Row, Root) {
					Some(Value) => Some(Value),

					None => {
						match Digest_Row(Root, Row) {
							Ok(Some((SHA, Bytes))) => Some(Ok((SHA, Bytes))),

							Ok(None) => None,

							Err(Why) => Some(Err(Why)),
						}
					},
				};

				match Current {
					None => {
						Local.push(Finding::New(
							Kind::MissingInput,
							Row.Path.clone(),
							format!(
								"input `{}` is missing; regenerate with: {Regen}",
								Row.Path
							),
							Regen,
						))
					},

				Some(Ok((SHA, Bytes))) => {
					let Same = Row_State::Same_Row(Row, &SHA, Bytes);

						if !Same {
							Local.push(Finding::New(
								Kind::StaleInput,
								Row.Path.clone(),
								format!(
									"input `{}`: recorded {} ({} bytes) now \
									 {} ({} bytes); regenerate with: {Regen}",
									Row.Path, Row.SHA256, Row.Bytes, SHA, Bytes
								),
								Regen,
							));
						}
					},

					Some(Err(Why)) => {
						Local.push(Finding::New(
							Kind::StaleInput,
							Row.Path.clone(),
							format!(
								"input `{}` is unreadable: {Why}; regenerate \
							 with: {Regen}",
								Row.Path
							),
							Regen,
						))
					},
				}
			},

			_ => {},
		}

		Local
	};

	#[cfg(not(target_family = "wasm"))]
	let Per_Row: Vec<Vec<Finding>> =
		crate::Execution::Rayon::Map(Inputs, |Row| Check_Row(Row));

	#[cfg(target_family = "wasm")]
	let Per_Row: Vec<Vec<Finding>> =
		Inputs.iter().map(|Row| Check_Row(Row)).collect();

	for Local in Per_Row {
		Findings.extend(Local);
	}

	Findings.sort();

	Findings.dedup();

	Findings
}

use std::path::Path;

use crate::Certificate::DigestRow;
use crate::Certificate::Row_State;

use super::super::Finding::{Kind::Enum as Kind, Struct as Finding};
use super::Digest_Row::Fn as Digest_Row;
