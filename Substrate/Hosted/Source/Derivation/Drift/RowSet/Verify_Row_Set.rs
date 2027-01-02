//! # Hosted::Derivation::Drift::RowSet::Verify_Row_Set: compare one declared redb row set against the store rows

/// Compare one declared redb row set against the store rows.
pub(super) fn Fn(Set: &Struct, Regen: &str) -> Vec<Finding> {
	let mut Findings: Vec<Finding> = Vec::new();

	for (Key, Expected) in &Set.Expected {
		let Expected_Digest = crate::Digest::Bytes::Fn(Expected.as_bytes());

		let Subject = format!("{}#{}", Set.Table, Key);

		match Set.Actual.get(Key) {
			None => {
				Findings.push(Finding::New(
					Kind::MissingRows,
					Subject,
					format!(
						"row `{Key}` in `{}` is missing from \
						 Target/Knowledge.redb; regenerate with: {Regen}",
						Set.Table
					),
					Regen,
				))
			},

			Some(Actual) => {
				let Actual_Digest = crate::Digest::Bytes::Fn(Actual.as_bytes());

				if Actual_Digest != Expected_Digest {
					Findings.push(Finding::New(
						Kind::StaleRows,
						Subject,
						format!(
							"row `{Key}` in `{}` is stale: recorded {} \
							 now {}; regenerate with: {Regen}",
							Set.Table, Expected_Digest, Actual_Digest
						),
						Regen,
					));
				}
			},
		}
	}

	for Key in Set.Actual.keys() {
		if !Set.Expected.contains_key(Key) {
			Findings.push(Finding::New(
				Kind::ExtraRows,
				format!("{}#{}", Set.Table, Key),
				format!(
					"row `{Key}` in `{}` is not produced by the fresh \
					 derivation; regenerate with: {Regen}",
					Set.Table
				),
				Regen,
			));
		}
	}

	Findings
}

use super::super::Finding::{Kind::Enum as Kind, Struct as Finding};
use super::Struct;
