//! # CLI::Run::Touches: the `Touches` verb
//!
//! ## Contract
//!
//! - `Fn(Arguments:&[String]) -> ()`: the `Touches` verb handler; reads the
//!   argv-shaped `Arguments` built by `CLI::Run::Fn`.
//!
//! ## Limits
//!
//! - Owns one verb; the dispatcher is `CLI::Run::Fn`.

pub fn Fn(Arguments:&[String]) {

	if Arguments.len() < 2 {
		super::Usage::Fn();
	}

	match crate::Rail::Read_Touches(std::path::Path::new(&Arguments[1])) {
		Ok(Rows) => {
			println!("{} touch(es)", Rows.len());

			for Each in Rows.iter().rev().take(16) {
				println!(
					"  {:<44} {} {} #{}",

					Each.Rail, Each.Event, Each.State, Each.Seq
				);
			}
		},

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	}
}
