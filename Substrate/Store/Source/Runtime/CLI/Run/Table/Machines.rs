//! # CLI::Run::Table::Machines: the `Machines` verb
//!
//! ## Contract
//!
//! - `Fn(Arguments:&[String]) -> ()`: the `Machines` verb handler; reads the
//!   argv-shaped `Arguments` built by `CLI::Run::Fn`.
//!
//! ## Limits
//!
//! - Owns one verb; the dispatcher is `CLI::Run::Fn`.

pub fn Fn(Arguments:&[String]) {

	if Arguments.len() < 2 {
		super::super::super::Lifecycle::Usage::Fn();
	}

	match crate::Lifecycle::Machine::Read(std::path::Path::new(&Arguments[1])) {
		Ok(Rows) => {
			println!("{} transition(s)", Rows.len());

			let mut Names:Vec<String> =
				Rows.iter().map(|Each| Each.Machine.clone()).collect();

			Names.sort();

			Names.dedup();

			for Name in Names {
				let States =
					crate::Lifecycle::Machine::States::Fn(&Rows, &Name);

				println!(
					"  {Name}: {} state(s), {} transition(s)",

					States.len(),

					Rows.iter().filter(|Each| Each.Machine == Name).count()
				);
			}
		},

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	}
}
