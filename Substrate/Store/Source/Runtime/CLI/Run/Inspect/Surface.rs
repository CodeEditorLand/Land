//! # CLI::Run::Inspect::Surface: the `Surface` verb
//!
//! ## Contract
//!
//! - `Fn(Arguments:&[String]) -> ()`: the `Surface` verb handler; reads the
//!   argv-shaped `Arguments` built by `CLI::Run::Fn`.
//!
//! ## Limits
//!
//! - Owns one verb; the dispatcher is `CLI::Run::Fn`.

/// List the node-declared services joined with their consumer counts and
/// boundary holes (`store surface <store>`).
pub fn Fn(Arguments:&[String]) {

	if Arguments.len() < 2 {
		super::super::super::Lifecycle::Usage::Fn();
	}

	let Path = std::path::Path::new(&Arguments[1]);

	let Services = S!(Take_Ok(
		crate::Contract::Service::Read(Path),

		Rows,

		Why,

		Compositional::Fatal!("store: {Why}", 1)
	));

	let Consumers = S!(Take_Ok(
		crate::Projection::Consumer::Read(Path),

		Rows,

		Why,

		Compositional::Fatal!("store: {Why}", 1)
	));

	let Boundaries = S!(Take_Ok(
		crate::Interface::Boundary::Read(Path),

		Rows,

		Why,

		Compositional::Fatal!("store: {Why}", 1)
	));

	let Holes:BBTreeMap<String, usize> = Boundaries
		.iter()
		.map(|Each| (Each.Service.clone(), Each.Holes))
		.collect();

	let Channels = S!(Take_Ok(
		crate::Contract::Channel::Read(Path),

		Rows,

		Why,

		Compositional::Fatal!("store: {Why}", 1)
	));

	let Reached:BBTreeMap<String, usize> = {
		let mut Map:BBTreeMap<String, usize> = BBTreeMap::new();

		for (_, Service) in
			crate::Contract::Channel::Reach::Fn(&Channels, &Services)

		{
			*Map.entry(Service).or_default() += 1;
		}

		Map
	};

	let mut Counts:BBTreeMap<String, BBTreeMap<String, usize>> =
		BBTreeMap::new();

	for Row in &Consumers {
		*Counts
			.entry(Row.Service.clone())
			.or_default()
			.entry(Row.Context.clone())
			.or_default() += 1;
	}

	let mut Ranked:Vec<(&crate::Contract::Service::Type, usize, usize)> =
		Services
			.iter()
			.filter(|Each| Each.Side == "node")
			.map(|Each| {
				let Key = format!("{}@{}", Each.ID, Each.Module);

				let Mix = Counts.get(&Key);

				let Node =
					Mix.and_then(|Each| Each.get("node")).copied().unwrap_or(0);

				let Total =
					Mix.map(|Each| Each.values().sum::<usize>()).unwrap_or(0);

				(Each, Node, Total)
			})
			.collect();

	Ranked.sort_by(|A, B| {
		B.1.cmp(&A.1).then(B.2.cmp(&A.2)).then(A.0.ID.cmp(&B.0.ID))
	});

	println!("{} node-declared service(s)", Ranked.len());

	for (Each, Node, Total) in Ranked.iter().take(20) {
		let Key = format!("{}@{}", Each.ID, Each.Module);

		let Holes = Holes.get(&Key).copied().unwrap_or(0);

		let Text = S!(Counts
			.get(&Key)
			.map(|Mix| {
				Mix.iter()
					.map(|(Context, Count)| format!("{Context}={Count}"))
					.collect::<Vec<_>>()
					.join(" ")
			})
			|> Default);

		let Reach = Reached.get(&Key).copied().unwrap_or(0);

		println!(
			"  {:<52} node={Node:<4} total={Total:<4} holes={Holes:<2} \
			 reach={Reach:<2} {Text}",
			Key
		);
	}
}

use bbtree::unsync::BBTreeMap;
