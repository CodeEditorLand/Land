//! # CLI::Run::Lifecycle::Compact: the `Compact` verb
//!
//! ## Contract
//!
//! - `Fn(Arguments:&[String]) -> ()`: the `Compact` verb handler; reads the
//!   argv-shaped `Arguments` built by `CLI::Run::Fn`, runs the shared
//!   `Derived::Compact` scheduler with label `store`, prints whether compaction
//!   made progress (`compact\tcompacted|no-op`) and then the scheduler outcome
//!   line with the reason, reclaimed bytes and measured usage.
//!
//! ## Limits
//!
//! - Owns one verb; the dispatcher is `CLI::Run::Fn`.

pub fn Fn(Arguments: &[String]) {
	let Store = super::Store_Path::Fn(Arguments);

	let Compacted = super::Unwrap::Fn(crate::Derived::Compact::Fn(Store));

	println!("compact\t{}", if Compacted { "compacted" } else { "no-op" });

	if let Some(Outcome) = crate::Derived::Compact::Metrics::Last(Store) {
		println!("{}", Outcome.Line());
	}
}
