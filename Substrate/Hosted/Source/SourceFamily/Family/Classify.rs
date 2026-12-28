//! # Hosted::SourceFamily::Family::Classify: source label classification
//!
//! ## Contract
//!
//! - `Fn(<Source>) -> &'static str`: classifies a corroboration source label
//!   into `Probe` (`Harness/Events.json` / `Events.json`), `Oracle`
//!   (`OracleExecution.json`), `Replay` (`Replay.json`), `Static`
//!   (`Policy.json` / `Unobservable.json`) or `Unknown`. A leading `<family>:`
//!   prefix is honored (`probe:`, `oracle:`, `replay:`, `static:`, `policy:`,
//!   `unobservable:`); bare ledger names are matched by path suffix.
//! - `MUST` honor the prefix case-insensitively before suffix matching
//!   (mechanism: the `split_once(':')` match).
//!
//! ## Limits
//!
//! - Pure string classification; no file reads.
//! - An unrecognised prefix falls through to suffix matching; a label with an
//!   unknown suffix is `Unknown`.

/// Classifies a corroboration source label into its declared family.
pub fn Fn(Source:&str) -> &'static str {

	let Trimmed = Source.trim();

	if let Some((Prefix, _)) = Trimmed.split_once(':') {
		match Prefix.to_ascii_lowercase().as_str() {
			"probe" => return super::Probe::Const,

			"oracle" => return super::Oracle::Const,

			"replay" => return super::Replay::Const,

			"static" | "policy" | "unobservable" => {
				return super::Static::Const;
			},

			_ => {},
		}
	}

	let Lower = Trimmed.to_ascii_lowercase();

	let Leaf = Lower.rsplit('/').next().unwrap_or(Lower.as_str());

	if Lower.contains("harness/events.json") || Leaf == "events.json" {
		return super::Probe::Const;
	}

	if Leaf == "replay.json" {
		return super::Replay::Const;
	}

	if Leaf == "oracleexecution.json" {
		return super::Oracle::Const;
	}

	if Leaf == "policy.json" || Leaf == "unobservable.json" {
		return super::Static::Const;
	}

	super::Unknown::Const
}
