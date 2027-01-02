//! # Hosted::ErrorTaxonomy::Test::Classify_Boundary_Text_Into_Typed_Failure_And_Project_Canonical_Row: classify boundary text into typed failure and project canonical row

#[test]
fn Fn() {
	let Mapped = Map_Result::Fn::<()>(
		Err("No such file or directory (os error 2)".to_string()),
		UnknownCode::Const,
	)
	.unwrap_err();

	assert_eq!(Mapped.Code, "common.filesystem.not-found");

	assert_eq!(
		Mapped.Raw.as_deref(),
		Some("No such file or directory (os error 2)")
	);

	assert_eq!(Mapped.Category, Category::Filesystem);

	let Row = Mapped.Into_Container("failure/filesystem-not-found");

	assert_eq!(Row.NoticeID, "failure/filesystem-not-found");

	assert_eq!(Row.Body, Mapped);

	assert!(Row.Validate().is_ok());

	let Prefixed = Failure::Struct::From_Text(
		"common.transport.timeout: deadline reached",
		"common.internal.unknown",
	);

	assert_eq!(Prefixed.Code, "common.transport.timeout");

	assert_eq!(
		Prefixed.Message,
		"common.transport.timeout: deadline reached"
	);

	let Fallback = Map_Error::Fn::<(), std::fmt::Error>(
		Err(std::fmt::Error),
		"common.rpc.handler-failed",
	)
	.unwrap_err();

	assert_eq!(Fallback.Code, "common.rpc.handler-failed");

	assert!(Fallback.Raw.is_some());

	let Unknown = Failure::Struct::From_Text(
		"something entirely unexpected",
		"common.internal.unknown",
	);

	assert_eq!(Unknown.Code, UnknownCode::Const);

	assert_eq!(
		Unknown.Raw.as_deref(),
		Some("something entirely unexpected")
	);
}

use super::super::Boundary::Map_Error;
use super::super::Boundary::Map_Result;
use super::super::Failure;
use super::super::Lookup::UnknownCode;
use super::super::Vocabulary::Category::Enum as Category;
