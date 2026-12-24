//! # Operational::Test::Context::Anonymous_And_Current_Defaults_Are_Empty
//!
//! ## Contract
//!
//! - `Type::Struct::Anonymous()` MUST clear every descriptive field and set
//!   `Seed` to zero; `Current::Fn()` outside any `With` MUST return
//!   `Anonymous`.
//!
//! ## Limits
//!
//! - Default fields only.

#[test]
fn Fn() {
	let Out = Type::Anonymous();

	assert!(Out.Sender.is_empty());

	assert!(Out.Timestamp.is_empty());

	assert!(Out.Connection.is_empty());

	assert!(Out.Auth.is_empty());

	assert!(Out.Database.is_empty());

	assert_eq!(Out.Seed, 0);

	assert_eq!(Current(), Out);

	assert!(Database().is_empty());
}

use Operational::Context::Current::Fn as Current;

use Operational::Context::Database::Fn as Database;

use Operational::Context::Type::Struct as Type;
