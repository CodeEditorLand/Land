//! # Syntactic::Test::Summary::summary_row_identity_and_links: summary rows are content-addressed and carry item links

#[test]
fn Fn() {
	let Items =
		vec![Summary::Item::New(String::from("mod"), String::from("Alpha"))];

	let Imports = vec![String::from("std::fmt")];

	let One =
		Summary::Type::New::Fn("Rust", Items.clone(), Imports.clone(), 17);

	let Same = Summary::Type::New::Fn("Rust", Items, Imports, 17);

	assert_eq!(One, Same, "equal summaries share one content-addressed row");

	assert!(One.NoticeID.starts_with("summary/"), "{}", One.NoticeID);

	let Other = Summary::Type::New::Fn("Rust", vec![], vec![], 17);

	assert_ne!(
		One.NoticeID, Other.NoticeID,
		"different bodies have different identities"
	);

	assert!(One.Validate().is_ok());

	let Item_Links = Summary::Type::Item_Links(&One);

	assert_eq!(Item_Links.len(), 1);

	assert_eq!(Item_Links[0].Body.From, One.NoticeID);

	assert_eq!(Item_Links[0].Body.To, One.Body.Items[0].NoticeID);

	assert_eq!(
		Item_Links[0].Body.Relation,
		::Carrier::RelationKind::Enum::Contains
	);

	let Import_Links = Summary::Type::Import_Links(&One);

	assert_eq!(Import_Links.len(), 1);

	assert_eq!(Import_Links[0].Body.From, One.NoticeID);

	assert_eq!(Import_Links[0].Body.To, "std::fmt");

	assert_eq!(
		Import_Links[0].Body.Relation,
		::Carrier::RelationKind::Enum::References
	);
}

use Syntactic::Summary;
