//! # CLI::Run::Action::Machine: the `Machine` verb
//!
//! ## Contract
//!
//! - `Fn(Arguments:&[String]) -> ()`: the `Machine` verb handler; reads the
//!   argv-shaped `Arguments` built by `CLI::Run::Fn`.
//!
//! ## Limits
//!
//! - Owns one verb; the dispatcher is `CLI::Run::Fn`.

pub fn Fn(Arguments:&[String]) {

	if Arguments.len() < 2 {
		super::super::super::Lifecycle::Usage::Fn();
	}

	let mut Rows = crate::Lifecycle::Machine::Defaults();

	for Each in crate::Workflow::Port::Defaults() {
		for Row in crate::Workflow::Port::Lifecycle::Fn(&Each) {
			if Rows.iter().any(|Known| Known.Key() == Row.Key()) {
				continue;
			}

			Rows.push(Row);
		}
	}

	match crate::Lifecycle::Machine::Write(
		std::path::Path::new(&Arguments[1]),

		&Rows,
	) {
		Ok(Count) => println!("machine\t{Count} transition(s) written"),

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	}
}
