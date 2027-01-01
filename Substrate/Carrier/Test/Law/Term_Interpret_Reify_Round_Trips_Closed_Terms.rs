//! # Carrier::Test::Law::Term_Interpret_Reify_Round_Trips_Closed_Terms: Term/Carrier isomorphism contract
//!
//! ## Contract
//!
//! - Every closed Term constructor (Record/Rel/Facet/Channel/Hole/Atom/Reflect)
//!   interprets to the matching Entity variant; Reify_Entity maps it back to
//!   the same canonical Term (L/C2).
//! - Open and compound Terms
//!   (Var/Abs/Apply/Pair/Left/Right/Product/Coproduct/Quote/Effect/
//!   Rewrite/Proof) have no interpretation: Interpret is None and Is_Closed is
//!   false (L7).
//! - Round_Trip holds for closed terms and trivially for open terms (None ==
//!   None).

use Carrier::{
	Atom,
	Channel,
	ChannelNotice,
	ContainerFields,
	Contains,
	Entity,
	EntityKind,
	Facet,
	FacetRow,
	Interpret_Term,
	Link,
	Nest,
	NoticeFacet,
	Placeholder,
	PlaceholderFields,
	PlaceholderState,
	Reify_Entity,
	Term,
	TermEffect,
	TermProof,
	TermRewrite,
};

fn Closed_Terms() -> Vec<(Term, EntityKind::Enum)> {
	let Record = Nest::From_Body(
		String::from("Container:root"),
		ContainerFields::Struct {
			Kind: String::from("Container"),
			Label: String::from("root"),
		},
	);

	let Link_Row = Link::<Contains>::New(
		String::from("Container:root"),
		String::from("Entity:child"),
		String::from("member"),
	);

	let Facet_Row = Facet::From_Body(
		String::from("Facet:Security"),
		FacetRow::Struct {
			ID: String::from("Facet:Security"),
			Facet: NoticeFacet::Enum::Security,
			Subject: String::from("Container:root"),
			Name: String::from("Security"),
			Value: String::from("guard"),
			Source: String::from("Authored"),
			Provenance: String::from("Test"),
			Weight: 1,
		},
	);

	let Channel_Row = ChannelNotice::From_Body(
		String::from("Channel:probe"),
		Channel::default(),
	);

	let Placeholder_Row = Placeholder::From_Body(
		String::from("Placeholder:Member"),
		PlaceholderFields::Struct {
			Slot: String::from("Member"),
			State: PlaceholderState::Enum::Missing,
			..PlaceholderFields::Struct::default()
		},
	);

	vec![
		(Term::Record(Record), EntityKind::Enum::Container),
		(Term::Rel(Link_Row.Body), EntityKind::Enum::Link),
		(Term::Facet(Facet_Row), EntityKind::Enum::Facet),
		(Term::Channel(Channel_Row), EntityKind::Enum::Channel),
		(Term::Hole(Placeholder_Row), EntityKind::Enum::Placeholder),
		(Term::Atom(Atom::Text(String::from("x"))), EntityKind::Enum::Atom),
	]
}

#[test]
fn Interpret_Reify_And_Round_Trip_Closed_Terms() {
	for (Term_Value, Kind) in Closed_Terms() {
		assert!(Term_Value.Is_Closed());

		assert!(Term_Value.Round_Trip());

		let Value = Term_Value.Interpret().expect("closed term interprets");

		assert_eq!(Value.Kind_Of(), Kind);

		assert_eq!(Reify_Entity(Value.clone()), Term_Value);

		assert_eq!(Interpret_Term(&Term_Value), Some(Value));

		assert_eq!(Reify_Entity(Value.clone()).Interpret(), Some(Value));
	}

	let Reflected = Term::Reflect(Entity::Atom(Atom::Bool(true)));

	assert!(Reflected.Is_Closed());

	assert!(Reflected.Round_Trip());

	assert_eq!(Reflected.Interpret(), Some(Entity::Atom(Atom::Bool(true))));

	let Open = vec![
		Term::Var(String::from("x")),
		Term::Abs(String::from("x"), Box::new(Term::Atom(Atom::Null))),
		Term::Apply(
			Box::new(Term::Atom(Atom::Null)),
			Box::new(Term::Atom(Atom::Null)),
		),
		Term::Pair(
			Box::new(Term::Atom(Atom::Null)),
			Box::new(Term::Atom(Atom::Null)),
		),
		Term::Left(Box::new(Term::Atom(Atom::Null))),
		Term::Right(Box::new(Term::Atom(Atom::Null))),
		Term::Product(
			Box::new(Term::Atom(Atom::Null)),
			Box::new(Term::Atom(Atom::Null)),
		),
		Term::Coproduct(
			Box::new(Term::Atom(Atom::Null)),
			Box::new(Term::Atom(Atom::Null)),
		),
		Term::Quote(Box::new(Term::Atom(Atom::Null))),
		Term::Effect(TermEffect::Struct::default()),
		Term::Rewrite(TermRewrite::Struct::default()),
		Term::Proof(TermProof::Struct::default()),
	];

	for Open_Term in Open {
		assert_eq!(Open_Term.Interpret(), None);

		assert!(!Open_Term.Is_Closed());

		assert!(Open_Term.Round_Trip());
	}
}
