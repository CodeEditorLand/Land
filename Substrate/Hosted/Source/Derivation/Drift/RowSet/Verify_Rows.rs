//! # Hosted::Derivation::Drift::RowSet::Verify_Rows: compare declared redb row sets against the store rows

/// Compare declared redb row sets against the store rows: missing keys,
/// stale values and extra store keys.
pub fn Fn(Rows: &[Struct], Regen: &str) -> Vec<Finding> {
	// Each row set's expected/actual digest comparison is independent; compare
	// sets concurrently on the shared Hosted Rayon pool (wasm sequential) and
	// fold below before the existing deterministic sort/dedup.
	#[cfg(not(target_family = "wasm"))]
	let Per_Set: Vec<Vec<Finding>> =
		crate::Execution::Rayon::Map(Rows, |Set| Verify_Row_Set(Set, Regen));

	#[cfg(target_family = "wasm")]
	let Per_Set: Vec<Vec<Finding>> =
		Rows.iter().map(|Set| Verify_Row_Set(Set, Regen)).collect();

	let mut Findings: Vec<Finding> = Vec::new();

	for Local in Per_Set {
		Findings.extend(Local);
	}

	Findings.sort();

	Findings.dedup();

	Findings
}

use super::super::Finding::Struct as Finding;
use super::{Struct, Verify_Row_Set::Fn as Verify_Row_Set};
