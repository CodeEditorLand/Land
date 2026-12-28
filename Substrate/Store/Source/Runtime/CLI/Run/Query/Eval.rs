//! # CLI::Run::Query::Eval: the `Eval` verb
//!
//! ## Contract
//!
//! - `Fn(Arguments:&[String]) -> ()`: the `Eval` verb handler; reads the
//!   argv-shaped `Arguments` built by `CLI::Run::Fn`.
//!
//! ## Limits
//!
//! - Owns one verb; the dispatcher is `CLI::Run::Fn`.

pub fn Fn(Arguments:&[String]) {

	// Store eval <store> <key>
	if Arguments.len() < 3 {
		super::super::super::Lifecycle::Usage::Fn();
	}

	match crate::Foundation::Eval::Fn(
		std::path::Path::new(&Arguments[1]),

		&Arguments[2],
	) {
		Ok(Text) => println!("{Text}"),

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	}
}
