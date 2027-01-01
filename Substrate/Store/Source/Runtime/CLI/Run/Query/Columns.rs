//! # CLI::Run::Query::Columns: the `Columns` verb
//!
//! ## Contract
//!
//! - `Fn(Arguments:&[String]) -> ()`: the `Columns` verb handler; reads the
//!   argv-shaped `Arguments` built by `CLI::Run::Fn`.
//!
//! ## Limits
//!
//! - Owns one verb; the dispatcher is `CLI::Run::Fn`.

pub fn Fn(Arguments:&[String]) {

	let Store = super::super::super::Lifecycle::Store_Path::Fn(Arguments);

	let Rows = match Arguments.get(2) {
		Some(Table) => {
			super::super::super::Lifecycle::Unwrap::Fn(
				crate::Projection::Column::Columns::Fn(Store, Table),
			)
		},

		None => {
			super::super::super::Lifecycle::Unwrap::Fn(
				crate::Projection::Column::Read(Store),
			)
		},
	};

	for Each in &Rows {
		println!(
			"column	{}/{} type={} default={} primary={} unique={} position={}",

			Each.Table,

			Each.Name,

			Each.Type,

			Each.Default,

			Each.Primary,

			Each.Unique,

			Each.Position
		);
	}

	println!("columns	{} column(s)", Rows.len());
}
