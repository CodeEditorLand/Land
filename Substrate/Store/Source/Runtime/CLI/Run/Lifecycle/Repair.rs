//! # CLI::Run::Lifecycle::Repair: the `Repair` verb
//!
//! ## Contract
//!
//! - `Fn(Arguments:&[String]) -> ()`: the `Repair` verb handler; reads the
//!   argv-shaped `Arguments` built by `CLI::Run::Fn` and prints the integrity
//!   outcome plus the re-sealed and removed metadata counts.
//!
//! ## Limits
//!
//! - Owns one verb; the dispatcher is `CLI::Run::Fn`.

pub fn Fn(Arguments:&[String]) {

	let Store = super::Store_Path::Fn(Arguments);

	let Outcome = super::Unwrap::Fn(crate::Derived::Repair::Fn(Store));

	println!(
		"repair\tintegrity={} sealed={} metadata removed={}",

		if Outcome.Integrity_Clean { "clean" } else { "repaired" },

		Outcome.Kinds_Sealed,

		Outcome.Metadata_Removed
	);
}
