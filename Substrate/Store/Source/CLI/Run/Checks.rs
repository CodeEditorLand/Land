//! # CLI::Run::Checks: the `Checks` verb
//!
//! ## Contract
//!
//! - `Fn(Arguments:&[String]) -> ()`: the `Checks` verb handler; reads the
//!   argv-shaped `Arguments` built by `CLI::Run::Fn`.
//!
//! ## Limits
//!
//! - Owns one verb; the dispatcher is `CLI::Run::Fn`.

pub fn Fn(Arguments:&[String]) {

	if Arguments.len() < 2 {
		super::Usage::Fn();
	}

	match crate::Check::Write(
		std::path::Path::new(&Arguments[1]),

		&crate::Check::Defaults(),
	) {
		Ok(Count) => {
			let Terminals = crate::Terminal::Write(
				std::path::Path::new(&Arguments[1]),

				&crate::Terminal::Defaults(),
			)
			.unwrap_or(0);

			let Connections = crate::Connection::Write(
				std::path::Path::new(&Arguments[1]),

				&crate::Connection::Defaults(),
			)
			.unwrap_or(0);

			let _ = crate::Reducer::Run(
				std::path::Path::new(&Arguments[1]),

				"Connection::Derive",
			);

			for Derive in [
				"View::Derive",

				"Column::Derive",

				"Index::Derive",

				"Listener::Derive",
			] {
				let _ = crate::Reducer::Run(
					std::path::Path::new(&Arguments[1]),

					Derive,
				);
			}

			let Keys = crate::Reducer::Run(
				std::path::Path::new(&Arguments[1]),

				"Key::Collect",
			)
			.unwrap_or_else(|Why| Why);

			println!(
				"checks	{Count} check(s) written; {Terminals} terminal(s) \
				 written; {Connections} connection(s) written; {Keys}"
			);
		},

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	}
}
