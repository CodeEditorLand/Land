//! # CLI::Run::Inspect::Listeners: the `Listeners` verb
//!
//! ## Contract
//!
//! - `Fn(Arguments:&[String]) -> ()`: the `Listeners` verb handler; reads the
//!   argv-shaped `Arguments` built by `CLI::Run::Fn`.
//!
//! ## Limits
//!
//! - Owns one verb; the dispatcher is `CLI::Run::Fn`.

pub fn Fn(Arguments:&[String]) {

	let Store = super::super::super::Lifecycle::Store_Path::Fn(Arguments);

	let After:u64 =
		Arguments.get(2).and_then(|Each| Each.parse().ok()).unwrap_or(0);

	let Rows = super::super::super::Lifecycle::Unwrap::Fn(
		crate::Projection::Listener::Read(Store),
	);

	for Each in &Rows {
		println!(
			"listener	{} table={} where={} view={}",

			Each.ID, Each.Table, Each.Where, Each.View
		);
	}

	let Batch = super::super::super::Lifecycle::Unwrap::Fn(
		crate::Projection::Listener::Batch::Fn(Store, After),
	);

	for Each in &Batch {
		println!(
			"update	seq={} reducer={} listeners={}",

			Each.Seq,

			Each.Reducer,

			Each.Listeners.join(",")
		);
	}

	println!("listeners	{} listener(s); {} update(s)", Rows.len(), Batch.len());
}
