//! # Operational::Test::Carrier: canonical context row behavior

#[test]
fn Context_Row_Is_Canonical_Container() {
	let Row =
		Operational::Context::Type::New(Operational::Context::Type::Body {
			Sender: String::from("caller"),
			Timestamp: String::new(),
			Connection: String::new(),
			Auth: String::new(),
			Database: String::new(),
			Seed: 7,
		});

	assert_eq!(Row.NoticeID, "context/caller:");

	assert_eq!(Row.Body.Seed, 7);

	assert!(Row.Validate().is_ok());

	assert_eq!(
		Operational::Carrier::ContextKind::Row_Count(&[Row.clone()]),
		Carrier::ContainerCount::New(1)
	);
}

use Carrier::ContainerRow;
