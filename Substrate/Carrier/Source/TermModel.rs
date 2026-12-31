//! # Carrier::TermModel: Term syntax, interpretation into Carrier semantics, algebra signature and morphism
//!
//! ## Contract
//!
//! - `Term` is the free entity-sorted syntax: closed constructors
//!   `Record`/`Rel`/`Facet`/`Channel`/ `Hole`/`Atom`/`Reflect`, open and
//!   compound constructors `Var`/`Abs`/`Apply`/`Pair`/`Left`/
//!   `Right`/`Product`/`Coproduct`/`Quote`, and the effect/rewrite/proof
//!   decorations.
//! - `Interpret` maps closed Term syntax homomorphically onto `Entity`
//!   semantics (Carrier law C2); `Reify_Entity` maps an Entity back to its
//!   canonical Term and `Round_Trip` proves the free algebra isomorphism for
//!   closed terms (interpretation is identity on reflected values).
//! - `Algebra` is the signature descriptor: name, closed carrier `SortKind` and
//!   the typed `OperationFields` operations; `Morphism` is the typed map
//!   between two sort carriers.
//! - `TermEffect`, `TermRewrite` and `TermProof` are typed rows, never stringly
//!   bags.
//!
//! ## Limits
//!
//! - Pure syntax/semantics value algebra; normalization, evaluation and
//!   rewriting stay with the owning Maintain generators and Elements.

/// Typed effect term: action, result and owner.
pub mod TermEffect {
	/// One effect term row.
	#[derive(
		Debug,
		Clone,
		PartialEq,
		Eq,
		Default,
		serde::Serialize,
		serde::Deserialize,
	)]
	pub struct Struct {
		/// Action label.
		pub Action: String,
		/// Result label.
		pub Result: String,
		/// Owning plane or owner.
		pub Owner: String,
	}
}
/// Typed rewrite term: rule, source and target labels.
pub mod TermRewrite {
	/// One rewrite term row.
	#[derive(
		Debug,
		Clone,
		PartialEq,
		Eq,
		Default,
		serde::Serialize,
		serde::Deserialize,
	)]
	pub struct Struct {
		/// Rewrite rule label.
		pub Rule: String,
		/// Source term label.
		pub From: String,
		/// Target term label.
		pub To: String,
	}
}
/// Typed proof term: claim and witness labels.
pub mod TermProof {
	/// One proof term row.
	#[derive(
		Debug,
		Clone,
		PartialEq,
		Eq,
		Default,
		serde::Serialize,
		serde::Deserialize,
	)]
	pub struct Struct {
		/// Claim label.
		pub Claim: String,
		/// Witness label.
		pub Witness: String,
	}
}

/// Free entity-sorted term syntax.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Term {
	/// Open variable.
	Var(String),
	/// Record constructor over one Container row.
	Record(Nest),
	/// Relation constructor over one link row.
	Rel(LinkRow),
	/// Facet decoration.
	Facet(Facet),
	/// Channel decoration.
	Channel(ChannelNotice),
	/// Typed placeholder hole.
	Hole(Placeholder),
	/// Primitive atom.
	Atom(Atom),
	/// Abstraction.
	Abs(String, Box<Term>),
	/// Application.
	Apply(Box<Term>, Box<Term>),
	/// Pair product.
	Pair(Box<Term>, Box<Term>),
	/// Left sum injection.
	Left(Box<Term>),
	/// Right sum injection.
	Right(Box<Term>),
	/// Product type constructor.
	Product(Box<Term>, Box<Term>),
	/// Coproduct type constructor.
	Coproduct(Box<Term>, Box<Term>),
	/// Quoted syntax.
	Quote(Box<Term>),
	/// Reflected semantics.
	Reflect(Entity),
	/// Effect term.
	Effect(TermEffect::Struct),
	/// Rewrite term.
	Rewrite(TermRewrite::Struct),
	/// Proof term.
	Proof(TermProof::Struct),
}
impl Term {
	/// Interprets a closed term into Carrier Entity semantics; open and
	/// compound terms are None.
	pub fn Interpret(&self) -> Option<Entity> {
		match self {
			Term::Record(Row) => Some(Entity::Container(Row.clone())),
			Term::Rel(Link) => Some(Entity::Link(Link.clone())),
			Term::Facet(Facet) => Some(Entity::Facet(Facet.clone())),
			Term::Channel(Channel) => Some(Entity::Channel(Channel.clone())),
			Term::Hole(Hole) => Some(Entity::Placeholder(Hole.clone())),
			Term::Atom(Atom) => Some(Entity::Atom(Atom.clone())),
			Term::Reflect(Value) => Some(Value.clone()),
			_ => None,
		}
	}
	/// Whether the term is closed (has a Carrier interpretation).
	pub fn Is_Closed(&self) -> bool { self.Interpret().is_some() }
	/// Whether interpretation commutes with reification (free-algebra
	/// isomorphism for closed terms).
	pub fn Round_Trip(&self) -> bool {
		match self.Interpret() {
			Some(Value) => Reify_Entity(Value).Interpret() == self.Interpret(),
			None => true,
		}
	}
}
/// Interprets a term into Carrier Entity semantics.
pub fn Interpret_Term(Term: &Term) -> Option<Entity> { Term.Interpret() }
/// Reifies an Entity into its canonical Term.
pub fn Reify_Entity(Value: Entity) -> Term {
	match Value {
		Entity::Container(Row) => Term::Record(Row),
		Entity::Link(Link) => Term::Rel(Link),
		Entity::Facet(Facet) => Term::Facet(Facet),
		Entity::Channel(Channel) => Term::Channel(Channel),
		Entity::Placeholder(Hole) => Term::Hole(Hole),
		Entity::Atom(Atom) => Term::Atom(Atom),
	}
}

/// Algebra signature descriptor: name, closed carrier sort and typed
/// operations.
#[derive(
	Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize,
)]
pub struct Algebra {
	/// Algebra name.
	pub Name: String,
	/// Closed carrier sort family of this algebra.
	pub Sort: SortKind::Enum,
	/// Typed operation descriptors of the signature.
	pub Operations: Vec<OperationFields::Struct>,
}
impl Algebra {
	/// Builds one algebra signature.
	pub fn New(
		Name: impl Into<String>,
		Sort: SortKind::Enum,
		Operations: Vec<OperationFields::Struct>,
	) -> Self {
		Self { Name: Name.into(), Sort, Operations }
	}
	/// Number of signature operations.
	pub fn Arity(&self) -> usize { self.Operations.len() }
	/// Whether the algebra declares no operations.
	pub fn Is_Empty(&self) -> bool { self.Operations.is_empty() }
}

/// Typed morphism between two sort carriers.
pub trait Morphism {
	/// Source sort.
	type From: Sort;
	/// Target sort.
	type To: Sort;
	/// Maps one source carrier value to its target carrier value.
	fn Map(
		&self,
		Value: &<Self::From as Sort>::Value,
	) -> <Self::To as Sort>::Value;
}
/// Identity morphism on one sort carrier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct IdentityMorphism<Subject: Sort> {
	Marker: std::marker::PhantomData<fn() -> Subject>,
}
impl<Subject: Sort> Morphism for IdentityMorphism<Subject>
where
	Subject::Value: Clone,
{
	type From = Subject;
	type To = Subject;
	fn Map(
		&self,
		Value: &<Subject as Sort>::Value,
	) -> <Subject as Sort>::Value {
		Value.clone()
	}
}

use crate::{
	Atom,
	ChannelNotice,
	Entity,
	Facet,
	LinkRow,
	Nest,
	OperationFields,
	Placeholder,
	Sort,
	SortKind,
};
