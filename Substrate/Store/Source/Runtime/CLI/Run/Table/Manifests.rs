//! # CLI::Run::Table::Manifests: the `Manifests` verb
//!
//! ## Contract
//!
//! - `Fn(Arguments:&[String]) -> ()`: the `Manifests` verb handler; reads the
//!   argv-shaped `Arguments` built by `CLI::Run::Fn`.
//!
//! ## Limits
//!
//! - Owns one verb; the dispatcher is `CLI::Run::Fn`.

pub fn Fn(Arguments:&[String]) {

	if Arguments.len() < 2 {
		super::super::super::Lifecycle::Usage::Fn();
	}

	match crate::Build::Manifest::Read(std::path::Path::new(&Arguments[1])) {
		Ok(Rows) => {
			println!("{} manifest(s)", Rows.len());

			for Each in Rows {
				println!(
					"  {:<16} included {} forbidden {}",

					Each.Composition,

					Each.Included.len(),

					Each.Forbidden.len()
				);
			}
		},

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	}
}
