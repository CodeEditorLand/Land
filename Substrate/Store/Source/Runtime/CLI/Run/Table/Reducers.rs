//! # CLI::Run::Table::Reducers: the `Reducers` verb
//!
//! ## Contract
//!
//! - `Fn(Arguments:&[String]) -> ()`: the `Reducers` verb handler; reads the
//!   argv-shaped `Arguments` built by `CLI::Run::Fn`.
//!
//! ## Limits
//!
//! - Owns one verb; the dispatcher is `CLI::Run::Fn`.

pub fn Fn(Arguments:&[String]) {

	if Arguments.len() < 2 {
		super::super::super::Lifecycle::Usage::Fn();
	}

	match crate::Flow::Reducer::Write(
		std::path::Path::new(&Arguments[1]),

		&crate::Flow::Reducer::Defaults(),
	) {
		Ok(Count) => {
			println!("reducers\t{Count} reducer(s) written");
		},

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	}
}
