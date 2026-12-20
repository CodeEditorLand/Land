//! # Hosted::SourceFamily: corroboration source family classification
//!
//! ## Contract
//!
//! - `Family_Of(Source:&str) -> &'static str`: classifies a corroboration
//!   source label into `Probe` (`Harness/Events.json` / `Events.json`),
//!   `Oracle` (`OracleExecution.json`), `Replay` (`Replay.json`), `Static`
//!   (`Policy.json` / `Unobservable.json`) or `Unknown`. A leading `<family>:`
//!   prefix is honored (`probe:`, `oracle:`, `replay:`, `static:`, `policy:`,
//!   `unobservable:`); bare ledger names are matched by path suffix.
//! - `Lineage_Of(Source:&str) -> &'static str`: collapses `Replay` into `Probe`
//!   because `Replay.json` is derived from the runtime probe ledger; every
//!   other family is its own lineage.
//! - `Independent_Families(Sources:&[String]) -> BBTreeSet<String>`: the sorted
//!   distinct known lineages of the given sources; unknown labels are ignored.
//! - `Independent(Sources:&[String]) -> bool`: true only when at least two
//!   distinct lineages are present; same-family sources (for example
//!   `Policy.json` and `Unobservable.json`, or `Harness/Events.json` and
//!   `Replay.json`) never satisfy independence.
//!
//! ## Limits
//!
//! - Pure string classification; no file reads.
//! - Unknown labels never contribute to independence.

use bbtree::unsync::BBTreeSet;

/// Runtime probe family (`Harness/Events.json`).
pub const PROBE:&str = "Probe";

/// Bounded oracle family (`OracleExecution.json`).
pub const ORACLE:&str = "Oracle";

/// Replay family (`Replay.json`), derived from the runtime probe ledger.
pub const REPLAY:&str = "Replay";

/// Static witness family (`Policy.json` / `Unobservable.json`).
pub const STATIC:&str = "Static";

/// Unclassified source label.
pub const UNKNOWN:&str = "Unknown";

/// Classifies a corroboration source label into its declared family.
pub fn Family_Of(Source:&str) -> &'static str {

	let Trimmed = Source.trim();

	if let Some((Prefix, _)) = Trimmed.split_once(':') {
		match Prefix.to_ascii_lowercase().as_str() {
			"probe" => return PROBE,

			"oracle" => return ORACLE,

			"replay" => return REPLAY,

			"static" | "policy" | "unobservable" => return STATIC,

			_ => {},
		}
	}

	let Lower = Trimmed.to_ascii_lowercase();

	let Leaf = Lower.rsplit('/').next().unwrap_or(Lower.as_str());

	if Lower.contains("harness/events.json") || Leaf == "events.json" {
		return PROBE;
	}

	if Leaf == "replay.json" {
		return REPLAY;
	}

	if Leaf == "oracleexecution.json" {
		return ORACLE;
	}

	if Leaf == "policy.json" || Leaf == "unobservable.json" {
		return STATIC;
	}

	UNKNOWN
}

/// Returns the independence lineage of a source: `Replay` collapses into
/// `Probe` because the replay ledger is derived from the probe ledger.
pub fn Lineage_Of(Source:&str) -> &'static str {

	match Family_Of(Source) {
		REPLAY => PROBE,

		Other => Other,
	}
}

/// Returns the sorted distinct known lineages of the given sources.
pub fn Independent_Families(Sources:&[String]) -> BBTreeSet<String> {

	let mut Out:BBTreeSet<String> = BBTreeSet::new();

	for Source in Sources {
		let Lineage = Lineage_Of(Source);

		if Lineage != UNKNOWN {
			Out.insert(Lineage.to_string());
		}
	}

	Out
}

/// Whether the sources span at least two distinct known lineages.
pub fn Independent(Sources:&[String]) -> bool {

	Independent_Families(Sources).len() >= 2
}
