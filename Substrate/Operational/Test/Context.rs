//! # Operational::Test::Context: invocation context, scope restore and RNG
//!
//! ## Contract
//!
//! - `Type::Anonymous()` MUST clear every descriptive field and set `Seed` to
//!   zero; `Current()` outside any `With` MUST return `Anonymous`.
//! - `With(<Context>, <Work>)` MUST make `<Context>` current for `<Work>`,
//!   return `<Work>`'s result unchanged and restore the previous context
//!   afterwards, including when `<Work>` panics.
//! - The deterministic draw counter MUST start at zero inside each `With`
//!   scope, advance per `Random()` call, and be restored with the previous
//!   scope, including after a panic.
//! - `Random_At(<Seed>, <Draw>)` MUST be pure and distinct across seeds and
//!   draws; `Random()` MUST match `Random_At(<Seed>, <Draw>)` for the current
//!   context.
//! - `For_Lifecycle` MUST apply the sender/connection rules for `Init`,
//!   `Upgrade`, `Connected`, `Disconnected`, `Scheduled` and the unknown
//!   fallback.
//!
//! ## Limits
//!
//! - Thread-local scope only; no persistence or cross-thread sharing.
//! - The panic tests catch the unwind locally and do not inspect panic text.
//!
//! Because: reducers read the current context and deterministic seed, so
//! scope restoration and lifecycle sender rules are the boundary.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::panic::{AssertUnwindSafe, catch_unwind};

use Operational::Context::{self, Type};

fn Named(Name:&str, Seed:u64) -> Type {
	let mut Out = Type::Anonymous();

	Out.Sender = Name.to_string();

	Out.Database = "store-owner".to_string();

	Out.Seed = Seed;

	Out
}

#[test]
fn Anonymous_And_Current_Defaults_Are_Empty() {
	let Out = Type::Anonymous();

	assert!(Out.Sender.is_empty());

	assert!(Out.Timestamp.is_empty());

	assert!(Out.Connection.is_empty());

	assert!(Out.Auth.is_empty());

	assert!(Out.Database.is_empty());

	assert_eq!(Out.Seed, 0);

	assert_eq!(Context::Current(), Out);

	assert!(Context::Database().is_empty());
}

#[test]
fn With_Sets_Context_Restores_And_Propagates_Result() {
	let Outer = Named("outer", 7);

	assert_eq!(Context::Current(), Type::Anonymous());

	let Seen = Context::With(Outer.clone(), || {
		assert_eq!(Context::Current(), Outer);

		assert_eq!(Context::Database(), "store-owner");

		Ok("value")
	})
	.expect("work succeeds");

	assert_eq!(Seen, "value");

	assert_eq!(Context::Current(), Type::Anonymous());

	let Refused = Context::With(Outer.clone(), || -> Result<&str, String> {
		Err(String::from("no"))
	});

	assert_eq!(Refused, Err(String::from("no")));

	assert_eq!(Context::Current(), Type::Anonymous());
}

#[test]
fn Nested_With_Restores_The_Outer_Context() {
	let Outer = Named("outer", 1);

	let Inner = Named("inner", 2);

	Context::With(Outer.clone(), || {
		assert_eq!(Context::Current(), Outer);

		Context::With(Inner.clone(), || {
			assert_eq!(Context::Current(), Inner);

			Ok(())
		})
		.expect("inner succeeds");

		assert_eq!(Context::Current(), Outer);

		Ok(())
	})
	.expect("outer succeeds");

	assert_eq!(Context::Current(), Type::Anonymous());
}

#[test]
fn With_Restores_Context_After_Panic() {
	let Outer = Named("outer", 3);

	let Inner = Named("inner", 4);

	let Panicked = catch_unwind(AssertUnwindSafe(|| {
		let _ = Context::With(Inner.clone(), || -> Result<(), String> {
			panic!("inner failed");
		});
	}));

	assert!(Panicked.is_err());

	assert_eq!(Context::Current(), Type::Anonymous());

	Context::With(Outer.clone(), || {
		let Panicked = catch_unwind(AssertUnwindSafe(|| {
			let _ = Context::With(Inner, || -> Result<(), String> {
				panic!("inner failed");
			});
		}));

		assert!(Panicked.is_err());

		assert_eq!(Context::Current(), Outer);

		Ok(())
	})
	.expect("outer succeeds");

	assert_eq!(Context::Current(), Type::Anonymous());
}

#[test]
fn Random_At_Is_Pure_And_Random_Uses_The_Current_Seed() {
	assert_eq!(Context::Random_At(42, 0), Context::Random_At(42, 0));

	assert_ne!(Context::Random_At(42, 0), Context::Random_At(42, 1));

	assert_ne!(Context::Random_At(42, 0), Context::Random_At(43, 0));

	let Context_Value = Named("seed", 7);

	Context::With(Context_Value, || {
		assert_eq!(Context::Random(), Context::Random_At(7, 0));

		assert_eq!(Context::Random(), Context::Random_At(7, 1));

		Ok(())
	})
	.expect("draws");
}

#[test]
fn Draw_Counter_Resets_Per_Scope_And_Restores_After_Panic() {
	let Outer = Named("outer", 7);

	let Inner = Named("inner", 9);

	Context::With(Outer, || {
		assert_eq!(Context::Random(), Context::Random_At(7, 0));

		Context::With(Inner, || {
			assert_eq!(Context::Random(), Context::Random_At(9, 0));

			assert_eq!(Context::Random(), Context::Random_At(9, 1));

			Ok(())
		})
		.expect("inner succeeds");

		assert_eq!(Context::Random(), Context::Random_At(7, 1));

		let Panicked = catch_unwind(AssertUnwindSafe(|| {
			let _ =
				Context::With(Named("inner", 9), || -> Result<(), String> {
					panic!("inner failed");
				});
		}));

		assert!(Panicked.is_err());

		assert_eq!(Context::Random(), Context::Random_At(7, 2));

		Ok(())
	})
	.expect("outer succeeds");

	assert_eq!(Context::Current(), Type::Anonymous());

	assert_eq!(Context::Random(), Context::Random_At(0, 0));
}

#[test]
fn For_Lifecycle_Applies_Sender_And_Connection_Rules() {
	for Phase in ["Init", "Upgrade"] {
		let Out = Context::For_Lifecycle(Phase, "store-owner", "conn-1");

		assert_eq!(Out.Sender, "store-owner", "{Phase} runs as owner");

		assert_eq!(Out.Database, "store-owner");

		assert!(Out.Connection.is_empty(), "{Phase} has no connection");
	}

	for Phase in ["Connected", "Disconnected"] {
		let Out = Context::For_Lifecycle(Phase, "store-owner", "conn-9");

		assert_eq!(Out.Sender, "store-owner", "{Phase} runs as owner");

		assert_eq!(Out.Database, "store-owner");

		assert_eq!(Out.Connection, "conn-9", "{Phase} keeps the connection");
	}

	let Scheduled =
		Context::For_Lifecycle("Scheduled", "store-owner", "conn-9");

	assert_eq!(Scheduled.Sender, "store-owner");

	assert_eq!(Scheduled.Database, "store-owner");

	assert!(Scheduled.Connection.is_empty());

	let Unknown = Context::For_Lifecycle("Unknown", "store-owner", "conn-9");

	assert_eq!(Unknown.Database, "store-owner");

	assert!(Unknown.Sender.is_empty());

	assert!(Unknown.Connection.is_empty());
}
