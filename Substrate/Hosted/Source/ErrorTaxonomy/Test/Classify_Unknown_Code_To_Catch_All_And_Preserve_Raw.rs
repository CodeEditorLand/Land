//! # Hosted::ErrorTaxonomy::Test::Classify_Unknown_Code_To_Catch_All_And_Preserve_Raw: classify unknown code to catch all and preserve raw

#[test]
fn Fn() {
	assert!(Find::Fn("common.no-such-code").is_none());

	let Entry = Classify::Fn("common.no-such-code");

	assert_eq!(Entry.Code, UnknownCode::Const);

	let Failure = Failure::Struct::From_Code("common.no-such-code", &[]);

	assert_eq!(Failure.Code, UnknownCode::Const);

	assert_eq!(Failure.Raw_Code.as_deref(), Some("common.no-such-code"));

	assert_eq!(Failure.Category, Category::Internal);
}

use super::super::Failure;
use super::super::Lookup::Classify;
use super::super::Lookup::Find;
use super::super::Lookup::UnknownCode;
use super::super::Vocabulary::Category::Enum as Category;
