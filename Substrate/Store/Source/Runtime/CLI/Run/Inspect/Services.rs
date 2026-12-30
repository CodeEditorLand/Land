//! # CLI::Run::Inspect::Services: the `Services` verb
//!
//! ## Contract
//!
//! - `Fn(Arguments:&[String]) -> ()`: the `Services` verb handler; reads the
//!   argv-shaped `Arguments` built by `CLI::Run::Fn`.
//!
//! ## Limits
//!
//! - Owns one verb; the dispatcher is `CLI::Run::Fn`.

pub fn Fn(Arguments:&[String]) {

	if Arguments.len() < 2 {
		super::super::super::Lifecycle::Usage::Fn();
	}

	match crate::Contract::Service::Read(std::path::Path::new(&Arguments[1])) {
		Ok(mut Rows) => {
			Rows.sort_by(|A, B| {
				B.Dependents.cmp(&A.Dependents).then(A.ID.cmp(&B.ID))
			});

			println!("{} service(s)", Rows.len());

			for Each in Rows.iter().take(12) {
				println!(
					"  {:<36} {:<8} {:>4} dependents  {}",

					Each.ID, Each.Side, Each.Dependents, Each.Module
				);
			}
		},

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	}
}
