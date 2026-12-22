//! # CLI::Run::Machine: the `Machine` verb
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
		super::Usage::Fn();
	}

	let mut Rows = crate::Machine::Defaults();

	for Each in crate::Port::Defaults() {
		for Row in crate::Port::Lifecycle(&Each) {
			if Rows.iter().any(|Known| Known.Key() == Row.Key()) {
				continue;
			}

			Rows.push(Row);
		}
	}

	match crate::Machine::Write(std::path::Path::new(&Arguments[1]), &Rows) {
		Ok(Count) => println!("machine\t{Count} transition(s) written"),

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	}
}
