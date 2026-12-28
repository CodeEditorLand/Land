//! # LibraryStore::Test::Schedule::a_procedure_refuses_to_run_inside_a_transaction: a procedure refuses to run inside a transaction
//!
//! ## Contract
//!
//! - `Fn` pins the `a_procedure_refuses_to_run_inside_a_transaction` case as
//!   authored.

#[test]
fn Fn() {

	let At = Scratch("proc-txn");

	LibraryStore::Foundation::Family::Txn::Fn(&At, || {
		let Err(Why) = LibraryStore::Workflow::Procedure::Dispatch::Fn(
			&At,

			"Key::Collect",
		) else {
			panic!("a procedure must not run inside a transaction");
		};

		assert!(Why.contains("inside a transaction"), "{Why}");

		Ok(())
	})
	.expect("txn");

	let _ = std::fs::remove_file(&At);
}

use std::path::PathBuf;

use LibraryStore::Flow::Schedule;

use crate::Support::Shared::Scratch::Fn as Scratch;
