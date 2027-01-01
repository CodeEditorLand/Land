//! # Eliminate::Fallback::Glob: the default file pattern
//!
//! ## Contract
//!
//! - `Const`: the glob `"**/*.{rs,ts,tsx,js,jsx,mjs,cjs}"` used when no
//!   `--Glob` is given.
//! - `MUST` be the one literal the argument parser and the options default both
//!   read (mechanism: `CLI::Eliminate` and
//!   `Eliminate::Contract::Options::ContractOptionsRow::Default`).
//!
//! ## Limits
//!
//! - Selects Rust and script source only; does not select other files.
//! - Does not compile the pattern; `Process::Glob` does.
//!
//! Because: the flag and the fallback must be one literal, not two spellings.

/// The glob pattern used when no explicit pattern is supplied.
pub const Const: &str = "**/*.{rs,ts,tsx,js,jsx,mjs,cjs}";
