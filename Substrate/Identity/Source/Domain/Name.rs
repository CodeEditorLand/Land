//! # Identity::Domain::Name: the namespace one question is separated by
//!
//! ## Contract
//!
//! - `Type::DomainNameType`: the domain string one question is separated by.
//! - `Fn(Question, &Schema::IdentitySchema, Profile) -> Type::DomainNameType`:
//!   build `Land.Identity.<Question>.v1` for schema 1 under `Declared`, and
//!   `Land.Identity.<Question>.v<Schema>.<Profile>` for every other
//!   combination.
//! - `Type::DomainNameType::Text(&self) -> &str`: the domain string itself.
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
//! Cohesive mechanism: `Type::DomainNameType` is the value `Fn` constructs and
//! `Type::Text` reads; both are the one domain-namespace definition.
//!
//! Schema index: this file holds `Name::Fn` and declares `Type`.

pub mod Type;

/// The namespace of one question, at one schema, under one profile.
pub fn Fn(
	Question: super::Question::DomainQuestion,

	Schema: &Schema::IdentitySchema,

	Profile: Profile::IdentityProfile,
) -> Type::DomainNameType {
	let Name = match (Schema.Value(), Profile) {
		(1, Profile::IdentityProfile::Declared) => {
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

	Type::DomainNameType(Name)
}

use super::super::{Profile, Schema};
