//! # Operational::Test::Context::Anonymous_And_Current_Defaults_Are_Empty: `Type::Anonymous::Fn()` MUST clear every descriptive field and set `Seed` to zero; `Current::Fn()` outside any `With` MUST return `Anonymous`
//!
//! ## Contract
//!
//! - `Type::Anonymous::Fn()` MUST clear every descriptive field and set `Seed`
//!   to zero; `Current::Fn()` outside any `With` MUST return `Anonymous`.
//!
//! ## Limits
//!
//! - Default fields only.

#[test]
fn Fn() {
	let Out = Anonymous();

	assert!(Out.Body.Sender.is_empty());

	assert!(Out.Body.Timestamp.is_empty());

	assert!(Out.Body.Connection.is_empty());

	assert!(Out.Body.Auth.is_empty());

	assert!(Out.Body.Database.is_empty());

	assert_eq!(Out.Body.Seed, 0);

	assert_eq!(Current(), Out);

	assert!(Database().is_empty());
}

use Operational::Context::{
	Current::Fn as Current,
	Database::Fn as Database,
	Type::Anonymous::Fn as Anonymous,
};
