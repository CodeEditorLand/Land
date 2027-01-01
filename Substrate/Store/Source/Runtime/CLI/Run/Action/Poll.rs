//! # CLI::Run::Action::Poll: the `Poll` verb
//!
//! ## Contract
//!
//! - `Fn(Arguments:&[String]) -> ()`: the `Poll` verb handler; reads the
//!   argv-shaped `Arguments` built by `CLI::Run::Fn`.
//!
//! ## Limits
//!
//! - Owns one verb; the dispatcher is `CLI::Run::Fn`.

pub fn Fn(Arguments: &[String]) {
	if Arguments.len() < 2 {
		super::super::super::Lifecycle::Usage::Fn();
	}

	let Store = &Arguments[1];

	// `From/Kind` or `From/Kind/Variant`; the strings are static because the
	// need outlives the call.
	let Parsed: Vec<(String, String, String)> = Arguments[2..]
		.iter()
		.map(|Each| {
			let Parts: Vec<&str> = Each.split('/').collect();

			(
				Parts.first().copied().unwrap_or("").to_string(),
				Parts.get(1).copied().unwrap_or("").to_string(),
				Parts.get(2).copied().unwrap_or("").to_string(),
			)
		})
		.collect();

	// `Need` borrows its strings, so the parsed arguments are used directly -
	// no leaked allocation for a CLI that lives for milliseconds.
	let Needs: Vec<crate::Runtime::Poll::Need::PollNeed<'_>> = Parsed
		.iter()
		.map(|(From, Kind, Variant)| {
			crate::Runtime::Poll::Need::PollNeed {
				From: From.as_str(),

				Kind: Kind.as_str(),

				Variant: Variant.as_str(),
			}
		})
		.collect();

	match crate::Runtime::Poll::Fn(std::path::Path::new(Store), &Needs) {
		Ok(Readiness) => {
			if Readiness.Ready {
				println!(
					"ready: {} artefact(s) published",
					Readiness.Published
				);
			} else {
				// A non-zero exit is the refusal: a build that continues on a
				// missing input is the defect this exists to prevent.
				eprintln!("waiting for {}", Readiness.Waiting.join(", "));

				std::process::exit(1);
			}
		},

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	}
}
