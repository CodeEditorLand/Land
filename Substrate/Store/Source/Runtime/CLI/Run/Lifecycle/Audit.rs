//! # CLI::Run::Lifecycle::Audit: the `Audit` verb
//!
//! ## Contract
//!
//! - `Fn(Arguments:&[String]) -> ()`: the `Audit` verb handler; reads the
//!   argv-shaped `Arguments` built by `CLI::Run::Fn` and prints every issue the
//!   read-only audit reports, one per line.
//!
//! ## Limits
//!
//! - Owns one verb; the dispatcher is `CLI::Run::Fn`.

pub fn Fn(Arguments: &[String]) {
	let Store = super::Store_Path::Fn(Arguments);

	let Issues = super::Unwrap::Fn(crate::Derived::Audit::Fn(Store));

	println!("audit\t{} issue(s)", Issues.len());

	for Issue in Issues {
		println!("  {Issue}");
	}
}
