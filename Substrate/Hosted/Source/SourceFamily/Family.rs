//! # Hosted::SourceFamily::Family: source label classification
//!
//! ## Contract
//!
//! - `Probe`, `Oracle`, `Replay`, `Static`, `Unknown`: the declared family
//!   names.
//! - `Fn(<Source>) -> &'static str`: classifies a corroboration source label
//!   into `Probe` (`Harness/Events.json` / `Events.json`), `Oracle`
//!   (`OracleExecution.json`), `Replay` (`Replay.json`), `Static`
//!   (`Policy.json` / `Unobservable.json`) or `Unknown`. A leading
//!   `<family>:` prefix is honored (`probe:`, `oracle:`, `replay:`,
//!   `static:`, `policy:`, `unobservable:`); bare ledger names are matched by
//!   path suffix.
//! - `MUST` honor the prefix case-insensitively before suffix matching
//!   (mechanism: the `split_once(':')` match).
//!
//! ## Limits
//!
//! - Pure string classification; no file reads.
//! - An unrecognised prefix falls through to suffix matching; a label with an
//!   unknown suffix is `Unknown`.

/// Runtime probe family (`Harness/Events.json`).
pub const Probe:&str = "Probe";

/// Bounded oracle family (`OracleExecution.json`).
pub const Oracle:&str = "Oracle";

/// Replay family (`Replay.json`), derived from the runtime probe ledger.
pub const Replay:&str = "Replay";

/// Static witness family (`Policy.json` / `Unobservable.json`).
pub const Static:&str = "Static";

/// Unclassified source label.
pub const Unknown:&str = "Unknown";

/// Classifies a corroboration source label into its declared family.
pub fn Fn(Source:&str) -> &'static str {
	let Trimmed = Source.trim();

	if let Some((Prefix, _)) = Trimmed.split_once(':') {
		match Prefix.to_ascii_lowercase().as_str() {
			"probe" => return Probe,

			"oracle" => return Oracle,

			"replay" => return Replay,

			"static" | "policy" | "unobservable" => return Static,

			_ => {},
		}
	}

	let Lower = Trimmed.to_ascii_lowercase();

	let Leaf = Lower.rsplit('/').next().unwrap_or(Lower.as_str());

	if Lower.contains("harness/events.json") || Leaf == "events.json" {
		return Probe;
	}

	if Leaf == "replay.json" {
		return Replay;
	}

	if Leaf == "oracleexecution.json" {
		return Oracle;
	}

	if Leaf == "policy.json" || Leaf == "unobservable.json" {
		return Static;
	}

	Unknown
}
