//! # Constructive::Requirement::Declaration::Validate: refuse an incomplete declaration
//!
//! ## Contract
//!
//! - `Fn(Specs:&[Spec::Struct]) -> Result<(), String>`: refuse an entry whose
//!   `ID`, `Subject`, `Predicate`, `Expected` or `Gate` is empty or
//!   whitespace-only, and refuse a duplicate `ID`; the refusal names the
//!   offending requirement and field.
//! - `MUST` accept the complete, unique table (`Table::Spec::Const`).
//!
//! ## Limits
//!
//! - Shape only; whether a gate is a real test or check is the repository
//!   test's question.

/// Refuse an incomplete or duplicate requirement declaration.
pub fn Fn(Specs:&[super::Spec::Struct]) -> Result<(), String> {

	let mut Seen = bbtree::unsync::BBTreeSet::new();

	for Each in Specs {
		for (Field, Value) in [
			("ID", Each.ID),

			("Subject", Each.Subject),

			("Predicate", Each.Predicate),

			("Expected", Each.Expected),

			("Gate", Each.Gate),
		] {
			match Value.trim().is_empty() {
				true => {
					return Err(format!(
						"requirement `{}` has an empty {Field}",

						Each.ID
					));
				},

				false => {},
			}
		}

		match Seen.insert(Each.ID) {
			true => {},

			false => {
				return Err(format!(
					"requirement `{}` is declared twice",

					Each.ID
				));
			},
		}
	}

	Ok(())
}

#[cfg(test)]
mod Tests {
	use super::super::{Spec::Struct as Spec, Table::Spec::Const as Declared};

	/// One complete requirement with the given id.
	fn Valid(ID:&'static str) -> Spec {
		Spec {
			ID,

			Subject:"Build/test",

			Predicate:"P",

			Expected:"E",

			Gate:"cargo test -p Build",
		}
	}

	/// A complete declaration with unique ids is accepted.
	#[test]
	fn Accepts_A_Complete_Declaration() {
		assert_eq!(
			Ok::<(), String>(()),

			super::Fn(&[Valid("One"), Valid("Two")])
		);
	}

	/// An empty or whitespace-only subject is refused by name.
	#[test]
	fn Refuses_An_Empty_Subject() {
		let Fault = super::Fn(&[Spec { Subject:"   ", ..Valid("No_Subject") }])
			.expect_err("empty subject refused");

		assert!(
			Fault.contains("No_Subject") && Fault.contains("Subject"),

			"{Fault}"
		);
	}

	/// An empty gate is refused by name.
	#[test]
	fn Refuses_An_Empty_Gate() {
		let Fault = super::Fn(&[Spec { Gate:"", ..Valid("No_Gate") }])
			.expect_err("empty gate refused");

		assert!(Fault.contains("No_Gate") && Fault.contains("Gate"), "{Fault}");
	}

	/// Every remaining declared field is refused when empty.
	#[test]
	fn Refuses_Other_Empty_Fields() {
		for (Field, Each) in [
			("ID", Spec { ID:"", ..Valid("x") }),

			("Predicate", Spec { Predicate:" ", ..Valid("P") }),

			("Expected", Spec { Expected:"\t", ..Valid("E") }),
		] {
			let Fault = super::Fn(&[Each]).expect_err("empty field refused");

			assert!(Fault.contains(Field), "{Field}: {Fault}");
		}
	}

	/// A duplicate id is refused.
	#[test]
	fn Refuses_A_Duplicate_ID() {
		let Fault = super::Fn(&[Valid("Same"), Valid("Same")])
			.expect_err("duplicate id refused");

		assert!(Fault.contains("Same") && Fault.contains("twice"), "{Fault}");
	}

	/// The committed declaration table satisfies the shape rules.
	#[test]
	fn The_Declared_Table_Is_Valid() {
		assert_eq!(Ok::<(), String>(()), super::Fn(Declared));
	}
}
