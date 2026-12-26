//! # CLI::Run::Table::Routes: the `Routes` verb
//!
//! ## Contract
//!
//! - `Fn(Arguments:&[String]) -> ()`: the `Routes` verb handler; reads the
//!   argv-shaped `Arguments` built by `CLI::Run::Fn`.
//!
//! ## Limits
//!
//! - Owns one verb; the dispatcher is `CLI::Run::Fn`.

pub fn Fn(Arguments:&[String]) {

	if Arguments.len() < 2 {
		super::super::super::Lifecycle::Usage::Fn();
	}

	match crate::Contract::Route::Read(std::path::Path::new(&Arguments[1])) {
		Ok(Rows) => {
			println!("{} route(s)", Rows.len());

			for Each in Rows {
				println!(
					"  {:<44} {:<18} {:<10} {:<14} {}",

					Each.Command,

					Each.Handler,

					Each.Owner,

					Each.Capability,

					Each.State
				);
			}
		},

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	}
}
