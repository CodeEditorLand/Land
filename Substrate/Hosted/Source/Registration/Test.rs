//! # Hosted::Registration::Test: broker refusal, replacement and release tests

fn Handle(Value: u64) -> Key { Key::Handle(Value) }

fn Identifier(Value: &str) -> Key { Key::Identifier(Value.to_string()) }

fn Selector(Value: &str) -> Key { Key::Selector(Value.to_string()) }

#[test]
fn Register_AcceptsNewKeysAndRefusesDuplicates() {
	let Table = Broker::New();

	let First = Table
		.Register("language-provider", Handle(7), "cocoon-main")
		.expect("new key");

	assert!(First.Created);

	assert_eq!(First.Entry.Owner, "cocoon-main");

	let Refused = Table
		.Register("language-provider", Handle(7), "cocoon-main")
		.expect_err("duplicate refused even for the same owner");

	assert_eq!(Refused.Kind, Refusal_Kind::Duplicate);

	assert_eq!(Refused.Code, "provider.registration.duplicate");

	assert_eq!(Refused.Existing_Owner.as_deref(), Some("cocoon-main"));

	assert_eq!(Refused.Attempted_Owner.as_deref(), Some("cocoon-main"));

	assert_eq!(Table.Len(), 1);
}

#[test]
fn Replace_UpdatesSameOwnerAndRefusesAnotherOwner() {
	let Table = Broker::New();

	assert!(
		Table
			.Replace("webview", Identifier("view:tree"), "cocoon-main")
			.expect("new")
			.Created
	);

	let Updated = Table
		.Replace("webview", Identifier("view:tree"), "cocoon-main")
		.expect("same owner replaces");

	assert!(!Updated.Created);

	let Refused = Table
		.Replace("webview", Identifier("view:tree"), "cocoon-other")
		.expect_err("another owner refused");

	assert_eq!(Refused.Kind, Refusal_Kind::Duplicate);

	assert_eq!(
		Table.Owner("webview", &Identifier("view:tree")).as_deref(),
		Some("cocoon-main")
	);
}

#[test]
fn Unregister_IsOwnerCheckedAndReleaseIsNot() {
	let Table = Broker::New();

	Table
		.Register("debug", Identifier("configuration:4"), "cocoon-main")
		.expect("register");

	let Refused = Table
		.Unregister("debug", &Identifier("configuration:4"), "other")
		.expect_err("owner mismatch");

	assert_eq!(Refused.Kind, Refusal_Kind::Not_Owner);

	assert_eq!(Refused.Code, "provider.registration.not-owner");

	assert!(Table.Contains("debug", &Identifier("configuration:4")));

	assert!(
		Table
			.Unregister("debug", &Identifier("configuration:4"), "cocoon-main")
			.is_ok()
	);

	let Unknown = Table
		.Unregister("debug", &Identifier("configuration:4"), "cocoon-main")
		.expect_err("absent");

	assert_eq!(Unknown.Kind, Refusal_Kind::Unknown);

	Table.Register("tasks", Handle(3), "cocoon-main").expect("register");

	assert!(Table.Release("tasks", &Handle(3)).is_some());

	assert!(Table.Release("tasks", &Handle(3)).is_none());
}

#[test]
fn SelectorKeysAreOrderedAndScopedByFamily() {
	let Table = Broker::New();

	Table
		.Register("quick-diff", Selector("**/*.ts"), "git")
		.expect("selector key");

	Table
		.Register("language-provider", Selector("**/*.ts"), "cocoon-main")
		.expect("same selector text in another family");

	assert_eq!(Table.Entries("quick-diff").len(), 1);

	assert_eq!(Table.Entries("language-provider").len(), 1);

	assert_eq!(Table.Generation(), 2);

	assert_eq!(Table.Clear(), 2);

	assert!(Table.Is_Empty());
}

#[test]
fn InvalidFamiliesOwnersAndEmptyKeysAreRefused() {
	let Table = Broker::New();

	assert_eq!(
		Table.Register("", Handle(1), "owner").expect_err("family").Kind,
		Refusal_Kind::Invalid
	);

	assert_eq!(
		Table.Register("tasks", Handle(1), "  ").expect_err("owner").Kind,
		Refusal_Kind::Invalid
	);

	assert_eq!(
		Table
			.Register("webview", Identifier("   "), "owner")
			.expect_err("key")
			.Kind,
		Refusal_Kind::Invalid
	);
}

#[test]
fn KeyTextMatchesTheSharedCanonicalForm() {
	assert_eq!(Handle(12).As_Str(), "handle:12");

	assert_eq!(Identifier("view:main").As_Str(), "identifier:view:main");

	assert_eq!(Selector("**/*.rs").As_Str(), "selector:**/*.rs");

	assert_eq!(Handle(1).Kind(), Key_Kind::Handle);

	assert_eq!(Identifier("x").Kind(), Key_Kind::Identifier);

	assert_eq!(Selector("x").Kind(), Key_Kind::Selector);
}

use super::{
	Broker::Broker,
	Key::Key,
	Key_Kind::Key_Kind,
	Refusal_Kind::Refusal_Kind,
};

/// Contract law rows: closed key-kind family, replace-by-key ownership and
/// absence of an unknown registration.
#[test]
fn Emit_Held_Law_Rows_For_Key_Kind_Family_Ownership_And_Absence() {
	let Table = Broker::New();

	let mut Rows = Carrier::Contract_Law_Rows();

	Rows.push(Carrier::Verify_Closed_Family(
		&[Key_Kind::Handle, Key_Kind::Identifier, Key_Kind::Selector],
		|Each| Each.As_Str(),
		Key_Kind::From_Str,
		"registration key kind family",
	));

	Rows.push(Carrier::Verify_Replace_By_Key(
		"webview/view:tree",
		String::from("cocoon-main"),
		String::from("cocoon-main"),
		|Key, Value: String| {
			let (Family, Name) = Key.split_once('/').expect("family/key");

			Table.Replace(Family, Identifier(Name), &Value).expect("replace");
		},
		|Key| {
			let (Family, Name) = Key.split_once('/').expect("family/key");

			Table.Get(Family, &Identifier(Name)).map(|Each| Each.Owner)
		},
		|| Table.Len(),
		"registration replaces a key without growing",
	));

	Rows.push(Carrier::Verify_Absence(
		Table.Get("webview", &Identifier("missing")),
		"unknown registration is absent",
	));

	assert!(Carrier::Assert_Held_Laws(&Rows).Validate().is_ok());
}
