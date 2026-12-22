//! # Identity::Domain::Name: the namespace one question is separated by
//!
//! ## Contract
//!
//! - `Type`: the domain string one question is separated by.
//! - `Fn(Question, &Schema::Type, Profile) -> Type`: build
//!   `Land.Identity.<Question>.v1` for schema 1 under `Declared`, and
//!   `Land.Identity.<Question>.v<Schema>.<Profile>` for every other
//!   combination.
//! - `Type::Text(&self) -> &str`: the domain string itself.
//! - `MUST` keep `Land.Identity.<Question>.v1` frozen for schema 1 under
//!   `Declared` (mechanism: first `match` arm).
//! - `MUST` include the profile in every other namespace (mechanism: second arm
//!   format string).
//! - Refuses a caller-supplied string and a schema-2 name without a profile
//!   (mechanism: only constructor takes enum, schema and profile).
//!
//! ## Limits
//!
//! - Does not parse a namespace back into a question.
//! - Does not validate schema values beyond `Schema::Value`.
//!
//! Because: the v1 vectors publish `Land.Identity.Build.v1`, while schema 2
//! must distinguish the two profiles so neither can stand in for the other.
//!
//! Cohesive mechanism: `Type` is the value `Fn` constructs and `Text` reads;
//! both are the one domain-namespace definition.

use super::super::{Profile, Schema};

/// The domain string one question is separated by.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Type(String);

/// The namespace of one question, at one schema, under one profile.
pub fn Fn(
	Question:super::Question::Enum,

	Schema:&Schema::Type,

	Profile:Profile::Enum,
) -> Type {

	let Name = match (Schema.Value(), Profile) {
		(1, Profile::Enum::Declared) => {
			format!("Land.Identity.{}.v1", Question.Text())
		},

		(Value, Profile) => {
			format!(
				"Land.Identity.{}.v{Value}.{}",

				Question.Text(),

				Profile.Name()
			)
		},
	};

	Type(Name)
}

impl Type {

	/// The domain string itself.
	pub fn Text(&self) -> &str { &self.0 }
}
