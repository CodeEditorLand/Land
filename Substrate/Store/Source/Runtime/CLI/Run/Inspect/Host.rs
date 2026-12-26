//! # CLI::Run::Inspect::Host: the `Host` verb
//!
//! ## Contract
//!
//! - `Fn(Arguments:&[String]) -> ()`: the `Host` verb handler; reads the
//!   argv-shaped `Arguments` built by `CLI::Run::Fn`.
//!
//! ## Limits
//!
//! - Owns one verb; the dispatcher is `CLI::Run::Fn`.

/// Print one host adapter and its entries as JSON: the reader for the non-Rust
/// Elements (Sky's build, scripts) that place artefacts from the contract.
pub fn Fn(Arguments:&[String]) {

	if Arguments.len() < 3 {
		super::super::super::Lifecycle::Usage::Fn();
	}

	let Store = std::path::Path::new(&Arguments[1]);

	let ID = &Arguments[2];

	let Hosts = S!(Take_Ok(crate::Interface::Host::Read(Store), Rows, Why, {
		Compositional::Fatal!("store: {Why}", 1);
	}));

	let Host =
		S!(Let_Some(Hosts.into_iter().find(|Each| &Each.ID == ID), Host, {
			Compositional::Fatal!("store: no host `{ID}`", 1);
		}));

	let Entries = S!(Take_Ok(
		crate::Interface::Host::Declaration::Entry::Read(Store),

		Rows,

		Why,

		{
			Compositional::Fatal!("store: {Why}", 1);
		}
	));

	let Entries:Vec<serde_json::Value> = Entries
		.into_iter()
		.filter(|Each| Each.Host == *ID)
		.map(|Each| {
			serde_json::json!({
				"From":Each.From,
				"Mode":Each.Mode,
				"To":Each.To,
			})
		})
		.collect();

	let Value = serde_json::json!({
		"Entries":Entries,
		"FrontendDist":Host.FrontendDist,
		"Id":Host.ID,
		"Root":Host.Root,
	});

	println!("{Value}");
}
