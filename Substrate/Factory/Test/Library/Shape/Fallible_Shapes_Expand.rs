//! # Factory::Test::Library::Shape::Fallible_Shapes_Expand: fallible shapes
//!
//! ## Contract
//!
//! - `Try_Anyhow`, `Require_Anyhow`, `Require_Anyhow_New`, `Context`,
//!   `Context_Anyhow`, `Require_With`, `Or_Else`, `Read`, `Write`, `Lift`,
//!   `Default` and `Parented` expand to their documented error and accessor
//!   forms.

#[test]
fn Fn() {

	let Try_Anyhow = Expand_Only(
		r#"fn f(V:Result<u32, String>) -> anyhow::Result<u32> {
	T!(Try_Anyhow(V, "failed"))
}"#,
	);

	assert!(
		Has(
			&Try_Anyhow,

			"(V).map_err(|Each| ::anyhow::anyhow!(\"failed\", Each))"
		),

		"{Try_Anyhow}"
	);

	let Require_Anyhow = Expand_Only(
		r#"fn f(V:Option<u32>) -> anyhow::Result<u32> {
	T!(Require_Anyhow(V, "missing"))
}"#,
	);

	assert!(
		Has(
			&Require_Anyhow,

			"(V).ok_or_else(|| ::anyhow::anyhow!(\"missing\"))"
		),

		"{Require_Anyhow}"
	);

	let New = Expand_Only(
		r#"fn f(V:Option<u32>) -> anyhow::Result<u32> {
	T!(Require_Anyhow_New(V, "missing"))
}"#,
	);

	assert!(
		Has(&New, "(V).ok_or_else(|| ::anyhow::anyhow!(\"missing\"))"),

		"{New}"
	);

	let Context = Expand_Only(
		r#"fn f(V:Result<u32, String>) -> Result<u32, String> {
	T!(Context(V, "context"))
}"#,
	);

	assert!(
		Has(
			&Context,

			"(V).map_err(|__Context_Cause| { format!(\"{}: {}\", \"context\", __Context_Cause) })"
		),

		"{Context}"
	);

	let Context_Anyhow = Expand_Only(
		r#"fn f(V:Result<u32, String>) -> anyhow::Result<u32> {
	T!(Context_Anyhow(V, "context"))
}"#,
	);

	assert!(
		Has(
			&Context_Anyhow,

			"(V).map_err(|Each| ::anyhow::Error::new(Each).context(\"context\"))"
		),

		"{Context_Anyhow}"
	);

	let Require_With = Expand_Only(
		r#"fn f(V:Option<u32>) -> Result<u32, String> {
	T!(Require_With(V, || String::from("missing")))
}"#,
	);

	assert!(
		Has(&Require_With, "(V).ok_or_else(|| String::from(\"missing\"))"),

		"{Require_With}"
	);

	let Or_Else = Expand_Only(
		r#"fn f(V:Option<u32>) -> Option<u32> {
	T!(Or_Else(V, || Some(1)))
}"#,
	);

	assert!(Has(&Or_Else, "(V).or_else(|| Some(1))"), "{Or_Else}");

	let Read = Expand_Only(
		r#"fn f(V:&std::sync::RwLock<u32>) -> u32 {
	let _ = T!(Read(V));
}"#,
	);

	assert!(
		Has(&Read, "(V).read().unwrap_or_else(|Each| Each.into_inner())"),

		"{Read}"
	);

	let Write = Expand_Only(
		r#"fn f(V:&std::sync::RwLock<u32>) {
	let _ = T!(Write(V));
}"#,
	);

	assert!(
		Has(&Write, "(V).write().unwrap_or_else(|Each| Each.into_inner())"),

		"{Write}"
	);

	let Lift = Expand_Only(r#"fn f(V:u32) -> Option<u32> { T!(Lift(V)) }"#);

	assert!(Has(&Lift, "(V).ok()"), "{Lift}");

	let Default =
		Expand_Only(r#"fn f(V:Option<u32>) -> u32 { T!(Default(V)) }"#);

	assert!(Has(&Default, "(V).unwrap_or_default()"), "{Default}");

	let Parented = Expand_Only(
		r#"fn f(P:&std::path::Path) -> Option<&std::path::Path> {
	T!(Parented(P))
}"#,
	);

	assert!(
		Has(&Parented, "(P).parent().and_then(|Each| Each.parent())"),

		"{Parented}"
	);
}

use crate::Support::{Expand_Only::Fn as Expand_Only, Has::Fn as Has};
