//! # LibraryStore::Test::Export::receipt_derives_from_all_eight_settled_steps: receipt derives from all eight settled steps
//!
//! ## Contract
//!
//! - `Fn` pins the `receipt_derives_from_all_eight_settled_steps` case as
//!   authored.

#[test]
fn Fn() {

	let Steps = Settled();

	assert_eq!(Steps.len(), 8, "the plan has eight non-retire steps");

	assert!(
		Steps.iter().all(|Each| Each.Outcome == "Settled"),

		"every step is Settled"
	);

	let Receipt = LibraryStore::Workflow::Procedure::Receipt::Fn(&Steps)
		.expect("derives the receipt");

	assert_eq!(Receipt.Element, "Maintain");

	assert_eq!(Receipt.Rule, "Procedure/Export");

	assert_eq!(Receipt.Revision, "input-abc");

	assert_eq!(
		Receipt.Output,

		LibraryStore::Workflow::Procedure::Plan_Digest::Fn(&Steps)
	);

	assert_eq!(Receipt.Gate, "Every_Settled_Step_Has_A_Receipt");

	assert_eq!(Receipt.Verdict, "admitted");

	let Prefix:String = Receipt.Output.chars().take(12).collect();

	assert_eq!(Receipt.ID, format!("debug-mountain-{Prefix}"));
}

use crate::Support::{
	Interface::Export::Settled::Fn as Settled,
	Shared::Fixture::Struct as Fixture,
};
