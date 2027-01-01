//! # Tabular::Query::Filter::Predicate: typed predicate terms over canonical Container rows
//!
//! ## Contract
//!
//! - `Operator::Enum` is closed (`Equals`, `Not_Equals`); `Term` is closed over
//!   canonical Container slot, typed descriptor field and typed facet terms.
//! - `Type::Allows` MUST evaluate a conjunction of typed terms against one
//!   canonical `Carrier::TypeDescriptor` Container row: every term must hold, a
//!   missing slot/field/facet fails both operators, and an empty predicate
//!   fails.
//! - `Type::Parse` MUST turn a boundary `Field=Value`/`Field!=Value` expression
//!   into typed terms: a closed core slot label becomes a slot term, any other
//!   non-empty name becomes a typed field term; a malformed term yields `None`.
//!
//! ## Limits
//!
//! - Pure predicate evaluation over canonical Container rows; JSON encoding
//!   stays at the Record::JSON wire boundary.

/// Closed predicate operator.
pub mod Operator {
	/// One comparison operator.
	#[derive(Debug, Clone, Copy, PartialEq, Eq)]
	pub enum Enum {
		/// The actual text equals the expected text.
		Equals,

		/// The actual text differs from the expected text.
		Not_Equals,
	}

	impl Enum {
		/// Canonical operator label.
		pub const fn As_Str(self) -> &'static str {
			match self {
				Enum::Equals => "=",

				Enum::Not_Equals => "!=",
			}
		}
	}
}

/// One typed predicate term over a canonical Container row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Term {
	/// Compare one closed core Container slot to a text value.
	Slot {
		/// Closed core slot.
		Slot: Carrier::Slot::Enum,

		/// Comparison operator.
		Operator: Operator::Enum,

		/// Expected text.
		Value: String,
	},

	/// Compare one typed descriptor field's referenced type to a text value.
	Field {
		/// Typed field name.
		Name: String,

		/// Comparison operator.
		Operator: Operator::Enum,

		/// Expected text.
		Value: String,
	},

	/// Compare one typed facet row's value to a text value.
	Facet {
		/// Closed facet family.
		Facet: Carrier::NoticeFacet::Enum,

		/// Facet row name, or empty for any row of the family.
		Name: String,

		/// Comparison operator.
		Operator: Operator::Enum,

		/// Expected text.
		Value: String,
	},
}

/// Conjunction of typed predicate terms over canonical Container rows.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Type {
	/// Typed conjunction terms.
	pub Terms: Vec<Term>,
}

impl Type {
	/// Builds one typed predicate from its terms.
	pub fn New(Terms: Vec<Term>) -> Self { Self { Terms } }

	/// Whether the predicate carries no terms.
	pub fn Is_Empty(&self) -> bool { self.Terms.is_empty() }

	/// Parses a boundary predicate expression into typed terms; `None` when
	/// malformed.
	pub fn Parse(Expr: &str) -> Option<Self> {
		let mut Terms: Vec<Term> = Vec::new();

		for Raw in Expr.split("&&") {
			let Raw = Raw.trim();

			if Raw.is_empty() {
				return None;
			}

			let (Name, Expected, Operator) =
				if let Some((Left, Right)) = Raw.split_once("!=") {
					(Left.trim(), Right.trim(), Operator::Enum::Not_Equals)
				} else if let Some((Left, Right)) = Raw.split_once('=') {
					(Left.trim(), Right.trim(), Operator::Enum::Equals)
				} else {
					return None;
				};

			if Name.is_empty() || Expected.is_empty() {
				return None;
			}

			let Term = match Carrier::Slot::Enum::From_Str(Name) {
				Some(Slot) => {
					Term::Slot { Slot, Operator, Value: Expected.to_string() }
				},

				None => {
					Term::Field {
						Name: Name.to_string(),

						Operator,

						Value: Expected.to_string(),
					}
				},
			};

			Terms.push(Term);
		}

		Some(Self { Terms })
	}

	/// Whether one canonical Container row satisfies every typed term.
	pub fn Allows(&self, Row: &Carrier::TypeDescriptor) -> bool {
		if self.Terms.is_empty() {
			return false;
		}

		for Term in &self.Terms {
			let (Actual, Operator, Expected) = match Term {
				Term::Slot { Slot, Operator, Value } => {
					(Slot_Text(Row, *Slot), *Operator, Value)
				},

				Term::Field { Name, Operator, Value } => {
					(Field_Text(Row, Name), *Operator, Value)
				},

				Term::Facet { Facet, Name, Operator, Value } => {
					(Facet_Text(Row, *Facet, Name), *Operator, Value)
				},
			};

			let Some(Actual) = Actual else {
				return false;
			};

			if (Operator == Operator::Enum::Equals) != (Actual == *Expected) {
				return false;
			}
		}

		true
	}
}

fn Slot_Text(
	Row: &Carrier::TypeDescriptor,

	Slot: Carrier::Slot::Enum,
) -> Option<String> {
	match Slot {
		Carrier::Slot::Enum::Identity => Some(Row.NoticeID.clone()),

		Carrier::Slot::Enum::Status => Some(Row.Status.As_Str().to_string()),

		Carrier::Slot::Enum::Authority => Some(Row.Authority.clone()),

		Carrier::Slot::Enum::Name => Some(Row.Body.Name.clone()),

		Carrier::Slot::Enum::Body => Some(Row.Body.TypeID.clone()),

		_ => None,
	}
}

fn Field_Text(Row: &Carrier::TypeDescriptor, Name: &str) -> Option<String> {
	Row.Body
		.Fields
		.iter()
		.find(|Each| Each.Name == Name)
		.map(|Each| Each.Type.clone())
}

fn Facet_Text(
	Row: &Carrier::TypeDescriptor,

	Facet: Carrier::NoticeFacet::Enum,

	Name: &str,
) -> Option<String> {
	let Facet_Row = Row.Facets.Get(Facet)?;

	if !Name.is_empty() && Facet_Row.Body.Name != Name {
		return None;
	}

	Some(Facet_Row.Body.Value.clone())
}
