//! # CLI::Run::Inspect::Subscriptions: the `Subscriptions` verb
//!
//! ## Contract
//!
//! - `Fn(Arguments:&[String]) -> ()`: the `Subscriptions` verb handler; reads
//!   the argv-shaped `Arguments` built by `CLI::Run::Fn`.
//!
//! ## Limits
//!
//! - Owns one verb; the dispatcher is `CLI::Run::Fn`.

pub fn Fn(Arguments:&[String]) {

	if Arguments.len() < 2 {
		super::super::super::Lifecycle::Usage::Fn();
	}

	match crate::Projection::Subscription::Read(std::path::Path::new(
		&Arguments[1],
	)) {
		Ok(Rows) => {
			println!("{} subscription(s)", Rows.len());

			for Each in Rows {
				println!(
					"  {:<24} {:<32} {:<12} {}",

					Each.ID, Each.Rail, Each.Consumer, Each.Detail
				);
			}
		},

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	}
}
