//! # CLI::Run::Action::Advance: the `Advance` verb
//!
//! ## Contract
//!
//! - `Fn(Arguments:&[String]) -> ()`: the `Advance` verb handler; reads the
//!   argv-shaped `Arguments` built by `CLI::Run::Fn`.
//!
//! ## Limits
//!
//! - Owns one verb; the dispatcher is `CLI::Run::Fn`.

pub fn Fn(Arguments:&[String]) {
	if Arguments.len() < 5 {
		super::super::super::Lifecycle::Usage::Fn();
	}

	let Store = std::path::Path::new(&Arguments[1]);

	match crate::Lifecycle::Machine::Read(Store) {
		Ok(Rows) => {
			match crate::Lifecycle::Machine::Advance::Fn(
				&Rows,
				&Arguments[2],
				&Arguments[3],
				&Arguments[4],
			) {
				Ok(To) => {
					println!(
						"advance\t{}:{} --{}--> {To}",
						Arguments[2], Arguments[3], Arguments[4]
					)
				},

				Err(Why) => {
					Compositional::Fatal!("store: {Why}", 1);
				},
			}
		},

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	}
}
