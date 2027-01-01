//! # CLI::Run::Query::Ask: the `Ask` verb
//!
//! ## Contract
//!
//! - `Fn(Arguments:&[String]) -> ()`: the `Ask` verb handler; reads the
//!   argv-shaped `Arguments` built by `CLI::Run::Fn`.
//!
//! ## Limits
//!
//! - Owns one verb; the dispatcher is `CLI::Run::Fn`.

pub fn Fn(Arguments:&[String]) {

	if Arguments.len() < 2 {
		super::super::super::Lifecycle::Usage::Fn();
	}

	match crate::Runtime::Ask::Fn(std::path::Path::new(&Arguments[1])) {
		Ok(Artefacts) => {
			println!("{} artefact(s) published", Artefacts.len());

			for Each in &Artefacts {
				println!(
					"  {:<12} {:<8} {:<44} {}",

					Each.Element, Each.Kind, Each.At, Each.Digest
				);
			}
		},

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	}
}
