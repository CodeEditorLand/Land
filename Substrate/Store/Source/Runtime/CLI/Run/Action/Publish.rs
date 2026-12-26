//! # CLI::Run::Action::Publish: the `Publish` verb
//!
//! ## Contract
//!
//! - `Fn(Arguments:&[String]) -> ()`: the `Publish` verb handler; reads the
//!   argv-shaped `Arguments` built by `CLI::Run::Fn`.
//!
//! ## Limits
//!
//! - Owns one verb; the dispatcher is `CLI::Run::Fn`.

pub fn Fn(Arguments:&[String]) {

	if Arguments.len() < 5 {
		super::super::super::Lifecycle::Usage::Fn();
	}

	let Store = &Arguments[1];

	let Element = &Arguments[2];

	let Kind = &Arguments[3];

	let At = &Arguments[4];

	let Variant = Arguments.get(5).map(|Each| Each.as_str()).unwrap_or("");

	match crate::Runtime::Publish::Fn(
		std::path::Path::new(Store),

		Element,

		Kind,

		At,

		Variant,
	) {
		Ok(Published) => {
			println!(
				"published {} {} at {} digest {}",

				Published.Element,

				Published.Kind,

				Published.At,

				Published.Digest
			);
		},

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	}
}
