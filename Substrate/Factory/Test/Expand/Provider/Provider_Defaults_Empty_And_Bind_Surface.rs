//! # Factory::Test::Expand::Provider::Provider_Defaults_Empty_And_Bind_Surface: provider surface
//!
//! ## Contract
//!
//! - Default and empty providers resolve nothing and watch nothing; the
//!   `Flags` provider resolves `enabled`, watches `Feature.txt`, refuses
//!   unknown and failing keys and rejects a non-string bind.

use Factory::Provider::{Empty, Provider};
use Factory::Provider::Provider::Trait as _;

use crate::Support::Defaults::Struct as Defaults;
use crate::Support::Flags::Struct as Flags;
use crate::Support::Has::Fn as Has;

#[test]
fn Fn() {
	let Default = Defaults;

	assert!(matches!(Default.Resolve("anything"), Ok(None)));
	assert!(Default.Watch().is_empty());

	let Nothing = Empty::Struct;

	assert!(matches!(Nothing.Resolve("enabled"), Ok(None)));
	assert!(Nothing.Watch().is_empty());

	assert_eq!(Flags.Watch(), vec![String::from("Feature.txt")]);
	assert!(matches!(Flags.Resolve("other"), Ok(None)));

	let Out = Factory::Expand::WithProvider::Fn(
		r#"fn f() -> bool { T!(Bind("enabled")) }"#,
		&[],
		"probe.rs",
		&Flags,
	)
	.expect("provider bind expands");

	assert!(!Out.contains("T!("), "{Out}");
	assert!(Has(&Out, "true"), "{Out}");

	let Why = Factory::Expand::WithProvider::Fn(
		r#"fn f() -> bool { T!(Bind("absent")) }"#,
		&[],
		"probe.rs",
		&Flags,
	)
	.expect_err("unknown key must refuse");

	assert!(Why.contains("no provider value"), "{Why}");
	assert!(Why.contains("absent"), "{Why}");
	assert!(Why.contains("probe.rs"), "{Why}");

	let Why = Factory::Expand::WithProvider::Fn(
		r#"fn f() -> bool { T!(Bind("boom")) }"#,
		&[],
		"probe.rs",
		&Flags,
	)
	.expect_err("provider error must surface");

	assert!(Why.contains("provider offline"), "{Why}");
	assert!(Why.contains("probe.rs"), "{Why}");

	let Why = Factory::Expand::WithProvider::Fn(
		r#"fn f() -> bool { T!(Bind(enabled)) }"#,
		&[],
		"probe.rs",
		&Flags,
	)
	.expect_err("malformed bind must refuse");

	assert!(Why.contains("string literal"), "{Why}");
}
