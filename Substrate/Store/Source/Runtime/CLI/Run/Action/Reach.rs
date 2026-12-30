//! # CLI::Run::Action::Reach: the `Reach` verb
//!
//! ## Contract
//!
//! - `Fn(Arguments:&[String]) -> ()`: the `Reach` verb handler; reads the
//!   argv-shaped `Arguments` built by `CLI::Run::Fn`.
//!
//! ## Limits
//!
//! - Owns one verb; the dispatcher is `CLI::Run::Fn`.

/// List the channel -> service reach pairs (`store reach <store>`).
pub fn Fn(Arguments:&[String]) {

	if Arguments.len() < 2 {
		super::super::super::Lifecycle::Usage::Fn();
	}

	let Path = std::path::Path::new(&Arguments[1]);

	let Channels = S!(Take_Ok(
		crate::Contract::Channel::Read(Path),

		Rows,

		Why,

		Compositional::Fatal!("store: {Why}", 1)
	));

	let Services = S!(Take_Ok(
		crate::Contract::Service::Read(Path),

		Rows,

		Why,

		Compositional::Fatal!("store: {Why}", 1)
	));

	let Pairs:Vec<(String, String)> =
		crate::Contract::Channel::Reach::Fn(&Channels, &Services)
			.into_iter()
			.filter(|(Channel, Service)| {
				match Arguments.get(2) {
					Some(Filter) => {
						Service.contains(Filter) || Channel.contains(Filter)
					},

					None => true,
				}
			})
			.collect();

	println!("{} reach pair(s)", Pairs.len());

	for (Channel, Service) in Pairs.iter() {
		println!("  {Channel} -> {Service}");
	}
}
