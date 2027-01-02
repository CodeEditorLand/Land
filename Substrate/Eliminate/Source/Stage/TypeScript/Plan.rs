//! # Eliminate::Stage::TypeScript::Plan: the checked script pass with denied promoted exports
//!
//! ## Contract
//!
//! - `Fn(Source:&str, FilePath:&str, Options:&Options, Denied:&[String], Validate:TypeScriptValidator) -> Result::ContractResultType<(Option<String>, usize)>`:
//!   run the checked TypeScript stage with the supplied error-count validator
//!   and keep the static import of any promotion whose exported name is listed
//!   in `Denied`, so a workspace propagation refusal can re-plan the file.
//! - Refuses a parse diagnostic as `Error::ContractErrorEnum::Script`
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Denies promotions by exported name; a denied export leaves its whole lazy
//!   import conversion static.
//! - Does not propagate across files; `Propagate` owns workspace caller updates.

/// Run the checked script pass with denied promoted export names.
///
/// # Errors
///
/// Returns `Error::ContractErrorEnum::Script` when the source does not parse
/// under the file's language.
pub fn Fn(
	Source: &str,

	FilePath: &str,

	Options: &Options::ContractOptionsRow,

	Denied: &[String],

	Validate: crate::Stage::TypeScript::Validator::TypeScriptValidator,
) -> crate::Contract::Result::ContractResultType<(Option<String>, usize)> {
	super::Support::Entry::Run::Plan(Source, FilePath, Options, Some(Validate), Denied)
}

use crate::Contract::Options;