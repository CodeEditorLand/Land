//! # CLI::Run::Lifecycle::Collect: the `Collect` verb
//!
//! ## Contract
//!
//! - `Fn(Arguments:&[String]) -> ()`: the `Collect` verb handler; reads the
//!   argv-shaped `Arguments` built by `CLI::Run::Fn` and prints the removed
//!   metadata and dropped table counts.
//!
//! ## Limits
//!
//! - Owns one verb; the dispatcher is `CLI::Run::Fn`.

pub fn Fn(Arguments:&[String]) {

	let Store = super::Store_Path::Fn(Arguments);

	let Outcome = super::Unwrap::Fn(crate::Derived::Collect::Fn(Store));

	println!(
		"collect\tmetadata removed={} tables dropped={}",

		Outcome.Metadata_Removed, Outcome.Tables_Dropped
	);
}
