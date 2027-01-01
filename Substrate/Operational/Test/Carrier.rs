//! # Operational::Test::Carrier: canonical context and activation row behavior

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

#[test]
fn Activation_Rows_Are_Canonical_Containers() {
	let Cue = Operational::Activation::Cue::New::Fn(
		"build.cell",
		Operational::Activation::Machine::ActivationMachine::Build,
	);

	assert_eq!(Cue.NoticeID, "cue/build.cell:build");

	assert_eq!(Cue.Origin.Generator, "Operational::Activation");

	assert!(Operational::Activation::Cue::Check::Fn(&Cue).is_ok());

	let Guard = Operational::Activation::Guard::New::Fn("allowed", true);

	assert_eq!(Guard.NoticeID, "guard/allowed:true");

	let Activation = Operational::Activation::Activation::New::Fn(
		Cue.clone(),
		Guard.clone(),
	);

	assert_eq!(
		Activation.NoticeID,
		format!(
			"activation/{}",
			Operational::Activation::Activation::Text::Fn(&Activation)
		)
	);

	assert!(
		Operational::Activation::Activation::Check::Fn(&Activation).is_ok()
	);

	let Attempt =
		Operational::Activation::Invocation::New::Fn(Activation.clone());

	assert_eq!(Attempt.Body.Attempt, 1);

	assert_eq!(
		Operational::Carrier::Invocation_Link(&Activation, &Attempt).Source(),
		Activation.NoticeID.as_str()
	);

	let Receipt = Operational::Activation::Receipt::New::Fn(
		Attempt,
		Operational::Activation::Outcome::ActivationOutcomeEnum::Completed,
		"evidence",
	);

	assert!(Operational::Activation::Receipt::Check::Fn(&Receipt).is_ok());

	assert_eq!(
		Operational::Carrier::Receipt_Link(&Receipt).Target(),
		Receipt.Body.Invocation.NoticeID.as_str()
	);

	assert_eq!(
		Operational::Carrier::CueKind::Row_Count(&[Cue]),
		Carrier::ContainerCount::New(1)
	);

	assert_eq!(
		Operational::Carrier::GuardKind::Row_Count(&[Guard]),
		Carrier::ContainerCount::New(1)
	);

	assert_eq!(
		Operational::Carrier::InvocationKind::Row_Count(&[Receipt
			.Body
			.Invocation
			.clone()]),
		Carrier::ContainerCount::New(1)
	);

	assert_eq!(
		Operational::Carrier::ReceiptKind::Row_Count(&[Receipt]),
		Carrier::ContainerCount::New(1)
	);

	assert_eq!(
		Operational::Carrier::ActivationKind::Row_Count(&[Activation]),
		Carrier::ContainerCount::New(1)
	);
}

use Carrier::ContainerRow;
