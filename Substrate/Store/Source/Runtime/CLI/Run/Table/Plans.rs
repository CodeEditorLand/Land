//! # CLI::Run::Table::Plans: the `Plans` verb
//!
//! ## Contract
//!
//! - `Fn(Arguments:&[String]) -> ()`: the `Plans` verb handler; reads the
//!   argv-shaped `Arguments` built by `CLI::Run::Fn`.
//!
//! ## Limits
//!
//! - Owns one verb; the dispatcher is `CLI::Run::Fn`.

pub fn Fn(Arguments:&[String]) {

	if Arguments.len() < 2 {
		super::super::super::Lifecycle::Usage::Fn();
	}

	match crate::Build::Plan::Read(std::path::Path::new(&Arguments[1])) {
		Ok(Rows) => {
			println!("{} plan(s)", Rows.len());

			for Each in Rows {
				println!(
					"  {:<16} {:<24} {} {}",

					Each.ID, Each.Schema, Each.Digest, Each.Revision
				);
			}
		},

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	}
}
