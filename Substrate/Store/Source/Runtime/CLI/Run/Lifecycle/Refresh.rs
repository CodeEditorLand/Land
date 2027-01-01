//! # CLI::Run::Lifecycle::Refresh: the `Refresh` verb
//!
//! ## Contract
//!
//! - `Fn(Arguments:&[String]) -> ()`: the `Refresh` verb handler; reads the
//!   argv-shaped `Arguments` built by `CLI::Run::Fn`.
//!
//! ## Limits
//!
//! - Owns one verb; the dispatcher is `CLI::Run::Fn`.

pub fn Fn(Arguments:&[String]) {

	if Arguments.len() < 3 {
		super::super::super::Lifecycle::Usage::Fn();
	}

	let Snapshot = super::super::super::Lifecycle::Unwrap::Fn(
		crate::Projection::View::Refresh::Fn(
			super::super::super::Lifecycle::Store_Path::Fn(Arguments),

			&Arguments[2],
		),
	);

	for (Table, Digest) in &Snapshot.Reads {
		println!("refresh	read {Table} {Digest}");
	}

	println!("refresh	{} digest={}", Snapshot.ID, Snapshot.Digest);
}
