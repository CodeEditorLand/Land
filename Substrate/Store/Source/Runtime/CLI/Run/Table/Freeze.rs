//! # CLI::Run::Table::Freeze: the `Freeze` verb
//!
//! ## Contract
//!
//! - `Fn(Arguments:&[String]) -> ()`: the `Freeze` verb handler; reads the
//!   argv-shaped `Arguments` built by `CLI::Run::Fn`.
//!
//! ## Limits
//!
//! - Owns one verb; the dispatcher is `CLI::Run::Fn`.

pub fn Fn(Arguments: &[String]) {
	if Arguments.len() < 2 {
		super::super::super::Lifecycle::Usage::Fn();
	}

	let Store = std::path::Path::new(&Arguments[1]);

	for ID in ["Freeze::Derive", "Lock::Write", "Lock::Verify"] {
		match crate::Flow::Reducer::Run(Store, ID) {
			Ok(Text) => {
				println!("freeze\t{Text}");
			},

			Err(Why) => {
				Compositional::Fatal!("store: {Why}", 1);
			},
		}
	}
}
