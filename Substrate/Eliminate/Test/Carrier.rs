//! # Eliminate::Test::Carrier: options and failure row behavior

#[test]
fn Options_And_Failure_Rows_Are_Canonical() {

	let Options = Eliminate::Contract::Options::New::Of(10);

	assert!(Options.Validate().is_ok());

	assert_eq!(Options.Body.MaxSize, 10);

	assert!(!Options.Body.InlineComments);

	let Inline = Eliminate::Contract::Options::New::With_Inline_Comments();

	assert!(Inline.Validate().is_ok());

	assert!(Inline.Body.InlineComments);

	let Failure = Eliminate::Carrier::Failure_From(
		&Eliminate::Contract::Error::ContractErrorEnum::Write {
			Path: String::from("File.rs"),
			Source: String::from("denied"),
		},
	);

	assert!(Failure.Validate().is_ok());

	assert_eq!(Failure.Body.Stage, "Write");
}
