//! # LibraryStore::Test::Export::plan_derives_one_pending_step_per_export_hook_in_order: plan derives one pending step per export hook in order
//!
//! ## Contract
//!
//! - `Fn` pins the `plan_derives_one_pending_step_per_export_hook_in_order`
//!   case as authored.

#[test]
fn Fn() {

	let Port = LibraryStore::Workflow::Port::Defaults()
		.into_iter()
		.find(|Each| Each.ID == "Procedure/Export")
		.expect("the export port is declared");

	let Steps = LibraryStore::Workflow::Procedure::Plan::Fn(
		&Port,

		"debug-mountain",

		"input-abc",
	)
	.expect("plans the export steps");

	assert_eq!(
		Steps.iter().map(|Each| Each.ID.as_str()).collect::<Vec<_>>(),

		vec![
			"Procedure/Export/resolve",

			"Procedure/Export/derive",

			"Procedure/Export/compile",

			"Procedure/Export/stage",

			"Procedure/Export/build",

			"Procedure/Export/package",

			"Procedure/Export/verify",

			"Procedure/Export/settle",
		],

		"the plan has one step per hook, excluding retire, in port order"
	);

	for Each in &Steps {
		assert_eq!(Each.Profile, "debug-mountain");

		assert_eq!(Each.Input, "input-abc");

		assert_eq!(Each.Outcome, "Pending");

		assert!(Each.Command.is_empty());

		assert!(Each.Gate.is_empty());

		assert!(Each.Receipt.is_empty());

		assert_eq!(Each.Digest.len(), 64, "digest `{}` is 64 hex", Each.Digest);

		assert!(
			Each.Digest.chars().all(|Char| Char.is_ascii_hexdigit()),

			"digest `{}` is hex",

			Each.Digest
		);
	}

	let Distinct:bbtree::unsync::BBTreeSet<&str> =
		Steps.iter().map(|Each| Each.Digest.as_str()).collect();

	assert_eq!(Distinct.len(), Steps.len(), "every step digest is distinct");
}

use crate::Support::Shared::Fixture::Struct as Fixture;
