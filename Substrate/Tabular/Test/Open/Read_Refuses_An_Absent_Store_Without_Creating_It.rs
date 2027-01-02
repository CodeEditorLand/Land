//! # Tabular::Test::Open::Read_Refuses_An_Absent_Store_Without_Creating_It: read refuses an absent store without creating it

#[test]
fn Fn() {
	let At = Scratch("absent");

	assert!(!At.is_file());

	let Fault = match Open::Access::Read::Fn(&At) {
		Ok(_) => panic!("absent store must error"),

		Err(Fault) => Fault,
	};

	assert!(Fault.contains("store absent"), "got: {Fault}");

	assert!(!At.is_file());
}

use redb::{ReadableDatabase, ReadableTable};
use Tabular::Storage::{Open, Table};

use crate::Support::Scratch::Fn as Scratch;
