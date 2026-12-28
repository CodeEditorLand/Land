//! # Hosted::Registration::Test: broker refusal, replacement and release tests

fn Handle(Value:u64) -> Key { Key::Handle(Value) }

fn Identifier(Value:&str) -> Key { Key::Identifier(Value.to_string()) }

fn Selector(Value:&str) -> Key { Key::Selector(Value.to_string()) }

#[test]
fn Register_AcceptsNewKeysAndRefusesDuplicates() {

	let Table = Broker::New();

	let First = Table
		.Register("languageFeatures", Handle(7), "cocoon-main")
		.expect("new key");

	assert!(First.Created);

	assert_eq!(First.Entry.Owner, "cocoon-main");

	let Refused = Table
		.Register("languageFeatures", Handle(7), "cocoon-main")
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
			.Replace("webviews", Identifier("view:tree"), "cocoon-main")
			.expect("new")
			.Created
	);

	let Updated = Table
		.Replace("webviews", Identifier("view:tree"), "cocoon-main")
		.expect("same owner replaces");

	assert!(!Updated.Created);

	let Refused = Table
		.Replace("webviews", Identifier("view:tree"), "cocoon-other")
		.expect_err("another owner refused");

	assert_eq!(Refused.Kind, Refusal_Kind::Duplicate);

	assert_eq!(
		Table.Owner("webviews", &Identifier("view:tree")).as_deref(),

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
		.Register("quickDiff", Selector("**/*.ts"), "git")
		.expect("selector key");

	Table
		.Register("languageFeatures", Selector("**/*.ts"), "cocoon-main")
		.expect("same selector text in another family");

	assert_eq!(Table.Entries("quickDiff").len(), 1);

	assert_eq!(Table.Entries("languageFeatures").len(), 1);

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
			.Register("webviews", Identifier("   "), "owner")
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
