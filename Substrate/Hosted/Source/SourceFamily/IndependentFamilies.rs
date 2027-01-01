//! # Hosted::SourceFamily::IndependentFamilies: the distinct known lineages
//!
//! ## Contract
//!
//! - `Fn(<Sources>) -> BBTreeSet<String>`: the sorted distinct known lineages
//!   of the given sources; unknown labels are ignored.
//! - `MUST` drop `Unknown` sources (mechanism: the `Lineage != Unknown` check).
//!
//! ## Limits
//!
//! - Returns lineage names, not the source labels that produced them.
//! - Deduplicates by lineage, so `Probe` and `Replay` yield one entry.

/// Returns the sorted distinct known lineages of the given sources.
pub fn Fn(Sources: &[String]) -> BBTreeSet<String> {
	let mut Out: BBTreeSet<String> = BBTreeSet::new();

	for Source in Sources {
		let Lineage = super::Lineage::Fn(Source);

		if Lineage != super::Family::Unknown::Const {
			Out.insert(Lineage.to_string());
		}
	}

	Out
}

use bbtree::unsync::BBTreeSet;
