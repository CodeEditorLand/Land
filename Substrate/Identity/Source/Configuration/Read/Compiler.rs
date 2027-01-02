//! # Identity::Configuration::Read::Compiler: the compiler's version
//!
//! ## Contract
//!
//! - `Fn(<Program>) -> Error::Result::ErrorResultType<String>`: the compiler's
//!   release and commit, as `rustc -vV` reports them.
//! - Refuses a spawn failure or a missing release line.
//!
//! ## Limits
//!
//! - Private to `Configuration::Read`; does not require a commit hash.

/// The compiler's release and commit, as `rustc -vV` reports them.
pub(super) fn Fn(
	Program: &str,
) -> super::super::super::Error::Result::ErrorResultType<String> {
	let Specification =
		Hosted::Process::Specification::Specification::New(Program).With_Arguments(["-vV"]);

	let Cancel = Hosted::Process::Cancellation::New();

	let Outcome = Hosted::Process::Run::Block(&Specification, &Cancel)
		.map_err(|Each| {
			super::super::super::Error::IdentityErrorEnum::Command(format!(
				"{Program} -vV: {Each}"
			))
		})?;

	let Text = Outcome.Stdout.Text();

	let mut Release = String::new();

	let mut Commit = String::new();

	for Line in Text.lines() {
		match Line.strip_prefix("release: ") {
			Some(Each) => Release = Each.trim().to_string(),

			None => {},
		}

		match Line.strip_prefix("commit-hash: ") {
			Some(Each) => Commit = Each.trim().to_string(),

			None => {},
		}
	}

	match Release.is_empty() {
		true => {
			Err(super::super::super::Error::IdentityErrorEnum::Command(
				format!("{Program} -vV named no release"),
			))
		},

		false => Ok(format!("{Release} {Commit}").trim().to_string()),
	}
}
