//! # Constructive::Test::Carrier: requirement row and gate link behavior

#[test]
fn Requirement_Row_And_Gate_Link_Resolve() {

	let Spec = Constructive::Requirement::Declaration::Spec::DeclarationSpec {
		ID: "R1",

		Subject: "Build",

		Predicate: "Has",

		Expected: "Gate",

		Gate: "Build.Gate",
	};

	let Row = Constructive::Carrier::Requirement_From(&Spec);

	assert_eq!(Row.Body.ID, "R1");

	assert!(Row.Validate().is_ok());

	let Link = Constructive::Carrier::Gate_Link(&Row);

	assert_eq!(Link.Source(), Row.NoticeID);

	assert_eq!(Link.Target(), "Build.Gate");
}
