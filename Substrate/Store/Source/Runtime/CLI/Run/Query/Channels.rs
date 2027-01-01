//! # CLI::Run::Query::Channels: the `Channels` verb
//!
//! ## Contract
//!
//! - `Fn(Arguments:&[String]) -> ()`: the `Channels` verb handler; reads the
//!   argv-shaped `Arguments` built by `CLI::Run::Fn`.
//!
//! ## Limits
//!
//! - Owns one verb; the dispatcher is `CLI::Run::Fn`.

pub fn Fn(Arguments: &[String]) {
	if Arguments.len() < 2 {
		super::super::super::Lifecycle::Usage::Fn();
	}

	match crate::Contract::Channel::Read(std::path::Path::new(&Arguments[1])) {
		Ok(Rows) => {
			let Filter = Arguments.get(2).map(|Each| Each.as_str());

			let Shown: Vec<&crate::Contract::Channel::Type> = Rows
				.iter()
				.filter(|Each| {
					match Filter {
						Some(ID) => Each.ID == ID,

						None => true,
					}
				})
				.collect();

			println!("{} channel(s)", Shown.len());

			for Each in Shown.iter().take(20) {
				let Target: String = Each
					.Target
					.chars()
					.take(70)
					.collect::<String>()
					.replace('\n', " ");

				println!(
					"  {:<32} {:<24} {:<8} {:<44} {}",
					Each.ID, Each.Service, Each.Side, Each.Module, Target
				);
			}
		},

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	}
}
