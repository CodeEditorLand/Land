//! # CLI::Run::Query::Consumers: the `Consumers` verb
//!
//! ## Contract
//!
//! - `Fn(Arguments:&[String]) -> ()`: the `Consumers` verb handler; reads the
//!   argv-shaped `Arguments` built by `CLI::Run::Fn`.
//!
//! ## Limits
//!
//! - Owns one verb; the dispatcher is `CLI::Run::Fn`.

/// List the consumer rows: the total and the top services with their context
/// mix.
pub fn Fn(Arguments: &[String]) {
	if Arguments.len() < 2 {
		super::super::super::Lifecycle::Usage::Fn();
	}

	match crate::Projection::Consumer::Read(std::path::Path::new(&Arguments[1]))
	{
		Ok(Rows) => {
			let Filter = Arguments.get(2).map(|Each| Each.as_str());

			let Rows: Vec<&crate::Projection::Consumer::Type> = Rows
				.iter()
				.filter(|Each| {
					match Filter {
						Some(Context) => Each.Context == Context,

						None => true,
					}
				})
				.collect();

			println!("{} consumer(s)", Rows.len());

			let mut Context_Totals: BBTreeMap<String, usize> = BBTreeMap::new();

			let mut By_Service: BBTreeMap<String, BBTreeMap<String, usize>> =
				BBTreeMap::new();

			for Row in &Rows {
				*Context_Totals.entry(Row.Context.clone()).or_default() += 1;

				*By_Service
					.entry(Row.Service.clone())
					.or_default()
					.entry(Row.Context.clone())
					.or_default() += 1;
			}

			let Contexts = Context_Totals
				.iter()
				.map(|(Context, Count)| format!("{Context}={Count}"))
				.collect::<Vec<_>>()
				.join(" ");

			println!("contexts	{Contexts}");

			let mut Ranked: Vec<(String, usize)> = By_Service
				.iter()
				.map(|(Key, Mix)| (Key.clone(), Mix.values().sum::<usize>()))
				.collect();

			Ranked.sort_by(|A, B| B.1.cmp(&A.1).then(A.0.cmp(&B.0)));

			for (Key, Total) in Ranked.into_iter().take(15) {
				let Some(Mix) = By_Service.get(&Key) else {
					continue;
				};

				let Text = Mix
					.iter()
					.map(|(Context, Count)| format!("{Context}={Count}"))
					.collect::<Vec<_>>()
					.join(" ");

				println!("  {:<48} {:>4}  {Text}", Key, Total);
			}
		},

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	}
}

use bbtree::unsync::BBTreeMap;
