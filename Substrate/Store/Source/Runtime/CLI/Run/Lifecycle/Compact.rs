//! # CLI::Run::Lifecycle::Compact: the `Compact` verb
//!
//! ## Contract
//!
//! - `Fn(Arguments:&[String]) -> ()`: the `Compact` verb handler; reads the
//!   argv-shaped `Arguments` built by `CLI::Run::Fn` and prints whether redb
//!   performed a compaction.
//!
//! ## Limits
//!
//! - Owns one verb; the dispatcher is `CLI::Run::Fn`.

pub fn Fn(Arguments:&[String]) {

	let Store = super::Store_Path::Fn(Arguments);

	let Compacted = super::Unwrap::Fn(crate::Derived::Compact::Fn(Store));

	println!("compact\t{}", if Compacted { "compacted" } else { "no-op" });
}
