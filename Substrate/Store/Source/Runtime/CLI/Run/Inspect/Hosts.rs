//! # CLI::Run::Inspect::Hosts: the `Hosts` verb
//!
//! ## Contract
//!
//! - `Fn(Arguments:&[String]) -> ()`: the `Hosts` verb handler; reads the
//!   argv-shaped `Arguments` built by `CLI::Run::Fn`.
//!
//! ## Limits
//!
//! - Owns one verb; the dispatcher is `CLI::Run::Fn`.

/// List the host adapters a dispersion packs for.
pub fn Fn(Arguments:&[String]) {

	if Arguments.len() < 2 {
		super::super::super::Lifecycle::Usage::Fn();
	}

	match crate::Interface::Host::Read(std::path::Path::new(&Arguments[1])) {
		Ok(Rows) => {
			println!("{} host(s)", Rows.len());

			for Each in Rows {
				println!(
					"  {:<16} {:<24} {}",

					Each.ID, Each.Root, Each.FrontendDist
				);
			}
		},

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	}
}
