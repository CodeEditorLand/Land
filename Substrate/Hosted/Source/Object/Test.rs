//! # Hosted::Object::Test: contract law rows: replace-by-key ownership, absence of unknown objects and the closed status family

use super::{Owner::Owner, Registry::Registry, Rejection::Rejection, *};

fn Owner_Of(Name: &str) -> Owner { Owner::New(Name) }

#[test]
fn Register_Refuses_Duplicate_And_Counts() {
	let Ledger: Registry = Registry::New();

	let First = Ledger
		.Register("status-item", "entry-1", Owner_Of("extension:one"), ())
		.expect("first registration succeeds");

	assert_eq!(First.Sequence, 1);

	let Second = Ledger.Register(
		"status-item",
		"entry-1",
		Owner_Of("extension:two"),
		(),
	);

	match Second {
		Err(Rejection::Duplicate {
			Family,
			ID,
			Existing_Owner,
			Attempting_Owner,
		}) => {
			assert_eq!(Family, "status-item");

			assert_eq!(ID, "entry-1");

			assert_eq!(Existing_Owner, "extension:one");

			assert_eq!(Attempting_Owner, "extension:two");
		},

		Other => panic!("expected duplicate refusal, got {Other:?}"),
	}

	assert_eq!(Ledger.Len(), 1);

	assert_eq!(Ledger.Counters().Registrations, 1);

	assert_eq!(Ledger.Counters().Duplicates_Refused, 1);

	assert_eq!(
		Ledger.Owner_Of("status-item", "entry-1"),
		Some(Owner_Of("extension:one"))
	);
}

#[test]
fn Upsert_Replaces_Same_Owner_And_Refuses_Another_Owner() {
	let Ledger: Registry<String> = Registry::New();

	let First = Ledger
		.Upsert(
			"command",
			"workbench.action.save",
			Owner_Of("extension:one"),
			"first".to_string(),
		)
		.expect("first upsert registers");

	let Second = Ledger
		.Upsert(
			"command",
			"workbench.action.save",
			Owner_Of("extension:one"),
			"second".to_string(),
		)
		.expect("same-owner upsert updates");

	assert_eq!(Second.Sequence, First.Sequence);

	assert_eq!(
		Ledger.Get("command", "workbench.action.save").map(|Entry| Entry.Value),
		Some("second".to_string())
	);

	let Refused = Ledger.Upsert(
		"command",
		"workbench.action.save",
		Owner_Of("extension:two"),
		"third".to_string(),
	);

	assert!(matches!(Refused, Err(Rejection::Duplicate { .. })));

	assert_eq!(Ledger.Counters().Registrations, 1);

	assert_eq!(Ledger.Counters().Updates, 1);

	assert_eq!(Ledger.Counters().Duplicates_Refused, 1);
}

#[test]
fn Update_And_Dispose_Require_The_Owner() {
	let Ledger: Registry<u32> = Registry::New();

	Ledger
		.Register("webview", "panel-1", Owner_Of("extension:one"), 1)
		.expect("register");

	let Wrong_Update =
		Ledger.Update("webview", "panel-1", &Owner_Of("extension:two"), 2);

	assert!(matches!(Wrong_Update, Err(Rejection::Not_Owner { .. })));

	let Right_Update = Ledger
		.Update("webview", "panel-1", &Owner_Of("extension:one"), 2)
		.expect("owner update");

	assert_eq!(Right_Update.Sequence, 1);

	let Wrong_Dispose =
		Ledger.Dispose("webview", "panel-1", &Owner_Of("extension:two"));

	assert!(matches!(Wrong_Dispose, Err(Rejection::Not_Owner { .. })));

	assert_eq!(Ledger.Len(), 1);

	let Removed = Ledger
		.Dispose("webview", "panel-1", &Owner_Of("extension:one"))
		.expect("owner dispose");

	assert_eq!(Removed.Value, 2);

	assert!(Ledger.Is_Empty());

	let Missing =
		Ledger.Dispose("webview", "panel-1", &Owner_Of("extension:one"));

	assert!(matches!(Missing, Err(Rejection::Unknown { .. })));

	assert_eq!(Ledger.Counters().Disposals, 1);
}

#[test]
fn Dispose_Owner_Removes_Only_That_Owners_Objects() {
	let Ledger: Registry = Registry::New();

	Ledger
		.Register("terminal", "1", Owner_Of("extension:one"), ())
		.expect("register");

	Ledger
		.Register("terminal", "2", Owner_Of("extension:one"), ())
		.expect("register");

	Ledger
		.Register("terminal", "3", Owner_Of("extension:two"), ())
		.expect("register");

	assert_eq!(Ledger.Count_For_Owner(&Owner_Of("extension:one")), 2);

	assert_eq!(Ledger.Dispose_Owner(&Owner_Of("extension:one")), 2);

	assert_eq!(Ledger.Len(), 1);

	assert_eq!(
		Ledger.Owner_Of("terminal", "3"),
		Some(Owner_Of("extension:two"))
	);

	assert_eq!(Ledger.Counters().Disposals, 2);
}

#[test]
fn Dom_Association_Is_Unique_And_Audit_Reports_Orphans_Missing_Duplicates() {
	let Ledger: Registry = Registry::New();

	Ledger
		.Register("scm-provider", "0", Owner_Of("stock:renderer"), ())
		.expect("register");

	Ledger
		.Register("scm-provider", "1", Owner_Of("stock:renderer"), ())
		.expect("register");

	let Stock_Owner = Owner_Of("stock:renderer");

	Ledger
		.Attach_Dom("scm-provider", "0", &Stock_Owner, "scm0")
		.expect("attach");

	let Conflict = Ledger.Attach_Dom("scm-provider", "1", &Stock_Owner, "scm0");

	match Conflict {
		Err(Rejection::Dom_Conflict {
			Handle,
			Existing_Family,
			Existing_ID,
			Attempting_Family,
			Attempting_ID,
		}) => {
			assert_eq!(Handle, "scm0");

			assert_eq!(Existing_Family, "scm-provider");

			assert_eq!(Existing_ID, "0");

			assert_eq!(Attempting_Family, "scm-provider");

			assert_eq!(Attempting_ID, "1");
		},

		Other => panic!("expected DOM conflict, got {Other:?}"),
	}

	assert_eq!(
		Ledger.Dom_Handle_Of("scm-provider", "0"),
		Some("scm0".to_string())
	);

	assert_eq!(Ledger.Dom_Handle_Of("scm-provider", "1"), None);

	Ledger
		.Attach_Dom("scm-provider", "1", &Stock_Owner, "scm1")
		.expect("attach");

	let Audit = Ledger.Audit_Dom(&[
		"scm1".to_string(),
		"scm1".to_string(),
		"scm9".to_string(),
	]);

	assert_eq!(Audit.Orphans, vec!["scm9".to_string()]);

	assert_eq!(Audit.Missing, vec!["scm0".to_string()]);

	assert_eq!(Audit.Duplicates, vec!["scm1".to_string()]);

	assert!(!Audit.Is_Clean());

	assert_eq!(Audit.Orphan_Count(), 1);

	assert_eq!(Ledger.Counters().Orphans_Detected, 1);

	let Clean = Ledger.Audit_Dom(&["scm0".to_string(), "scm1".to_string()]);

	assert!(Clean.Is_Clean());

	let Detached =
		Ledger.Detach_Dom("scm-provider", "1", &Stock_Owner).expect("detach");

	assert_eq!(Detached, Some("scm1".to_string()));

	assert_eq!(Ledger.Dom_Handle_Of("scm-provider", "1"), None);
}

#[test]
fn Invalid_Key_Owner_And_Dom_Are_Refused() {
	let Ledger: Registry = Registry::New();

	assert!(matches!(
		Ledger.Register("", "id", Owner_Of("extension:one"), ()),
		Err(Rejection::Invalid_Key { .. })
	));

	assert!(matches!(
		Ledger.Register("Status Item", "id", Owner_Of("extension:one"), ()),
		Err(Rejection::Invalid_Key { .. })
	));

	assert!(matches!(
		Ledger.Register("status-item", "bad id", Owner_Of("extension:one"), ()),
		Err(Rejection::Invalid_Key { .. })
	));

	assert!(matches!(
		Ledger.Register("status-item", "id", Owner_Of("   "), ()),
		Err(Rejection::Invalid_Owner { .. })
	));

	Ledger
		.Register("status-item", "id", Owner_Of("extension:one"), ())
		.expect("register");

	assert!(matches!(
		Ledger.Attach_Dom(
			"status-item",
			"id",
			&Owner_Of("extension:one"),
			"bad handle"
		),
		Err(Rejection::Invalid_Dom { .. })
	));

	assert_eq!(Ledger.Counters().Duplicates_Refused, 0);
}

#[test]
fn Clear_Keeps_Sequence_Monotonic_And_Disposes_Dom() {
	let Ledger: Registry = Registry::New();

	let Extension_Owner = Owner_Of("extension:one");

	Ledger
		.Register("terminal", "1", Extension_Owner.clone(), ())
		.expect("register");

	Ledger
		.Attach_Dom("terminal", "1", &Extension_Owner, "terminal-1")
		.expect("attach");

	assert_eq!(Ledger.Clear(), 1);

	assert!(Ledger.Is_Empty());

	assert!(Ledger.Audit_Dom(&["terminal-1".to_string()]).Orphans.len() == 1);

	let Next = Ledger
		.Register("terminal", "1", Extension_Owner, ())
		.expect("re-register after clear");

	assert_eq!(Next.Sequence, 2);

	assert_eq!(Ledger.Counters().Disposals, 1);
}

#[test]
fn Entries_Are_Ordered_And_Filtered_By_Family_Owner() {
	let Ledger: Registry<u32> = Registry::New();

	Ledger
		.Register("webview", "b", Owner_Of("extension:one"), 2)
		.expect("register");

	Ledger
		.Register("command", "a", Owner_Of("extension:two"), 1)
		.expect("register");

	Ledger
		.Register("webview", "a", Owner_Of("extension:two"), 3)
		.expect("register");

	let Keys: Vec<String> =
		Ledger.Entries().into_iter().map(|Entry| Entry.Key.Text()).collect();

	assert_eq!(Keys, vec!["command:a", "webview:a", "webview:b"]);

	assert_eq!(Ledger.Count_For_Family("webview"), 2);

	assert_eq!(Ledger.Count_For_Owner(&Owner_Of("extension:two")), 2);

	assert_eq!(Ledger.Get("command", "a").map(|Entry| Entry.Value), Some(1));

	assert!(Ledger.Contains("webview", "b"));

	assert!(!Ledger.Contains("webview", "missing"));
}

/// Contract law rows: replace-by-key ownership, absence of unknown objects and
/// the closed status family.
#[test]
fn Emit_Held_Law_Rows_For_Ownership_Replace_And_Absence() {
	let Ledger: Registry<u32> = Registry::New();

	let mut Rows = Carrier::Contract_Law_Rows();

	Rows.push(Carrier::Verify_Replace_By_Key(
		"status-item/entry-1",
		1u32,
		2u32,
		|Key, Value| {
			let (Family, ID) = Key.split_once('/').expect("family/id");

			Ledger
				.Upsert(Family, ID, Owner_Of("extension:one"), Value)
				.expect("upsert");
		},
		|Key| {
			let (Family, ID) = Key.split_once('/').expect("family/id");

			Ledger.Get(Family, ID).map(|Each| Each.Value)
		},
		|| Ledger.Len(),
		"object registry replaces a key without growing",
	));

	Rows.push(Carrier::Verify_Absence(
		Ledger.Get("status-item", "missing").map(|Each| Each.Value),
		"unknown object is absent",
	));

	assert!(Carrier::Assert_Held_Laws(&Rows).Validate().is_ok());
}
