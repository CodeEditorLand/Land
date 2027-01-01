//! # Constructive::Requirement::Declaration::Validate: refuse an incomplete declaration
//!
//! ## Contract
//!
//! - `Fn(Specs:&[Spec::DeclarationSpec]) -> Result<(), String>`: refuse an
//!   entry whose `ID`, `Subject`, `Predicate`, `Expected` or `Gate` is empty or
//!   whitespace-only, and refuse a duplicate `ID`; the refusal names the
//!   offending requirement and field.
//! - `MUST` accept the complete, unique table (`Table::Spec::Const`).
//!
//! ## Limits
//!
//! - Shape only; whether a gate is a real test or check is the repository
//!   test's question.

/// Refuse an incomplete or duplicate requirement declaration.
pub fn Fn(Specs: &[super::Spec::DeclarationSpec]) -> Result<(), String> {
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
	use super::super::{
		Spec::DeclarationSpec as Spec,
		Table::Spec::Const as Declared,
	};

	/// One complete requirement with the given id.
	fn Valid(ID: &'static str) -> Spec {
		Spec {
			ID,

			Subject: "Build/test",

			Predicate: "P",

			Expected: "E",

			Gate: "cargo test -p Build",
		}
	}

	/// A complete declaration with unique ids is accepted and every row
	/// projects to a valid canonical Requirement Container with its gate link.
	#[test]
	fn Accept_Complete_Declaration_And_Project_Valid_Requirement_Rows() {
		let Specs = [Valid("One"), Valid("Two")];

		assert_eq!(Ok::<(), String>(()), super::Fn(&Specs));

		for Each in &Specs {
			let Row = crate::Carrier::Requirement_From(Each);

			assert_eq!(Row.NoticeID, Each.ID);

			assert_eq!(Row.Body.ID, Each.ID);

			assert!(Row.Validate().is_ok());

			let Link = crate::Carrier::Gate_Link(&Row);

			assert_eq!(Link.NoticeID, Row.NoticeID);

			assert_eq!(Link.Body.Target, Each.Gate);
		}
	}

	/// An empty or whitespace-only field is refused by name, and its projected
	/// canonical row also fails validation.
	#[test]
	fn Refuse_Empty_Fields_By_Name() {
		for (Field, Each) in [
			("Subject", Spec { Subject: "   ", ..Valid("No_Subject") }),
			("Gate", Spec { Gate: "", ..Valid("No_Gate") }),
			("ID", Spec { ID: "", ..Valid("x") }),
			("Predicate", Spec { Predicate: " ", ..Valid("P") }),
			("Expected", Spec { Expected: "\t", ..Valid("E") }),
		] {
			let Row = crate::Carrier::Requirement_From(&Each);

			let Fault = super::Fn(&[Each]).expect_err("empty field refused");

			assert!(Fault.contains(Field), "{Field}: {Fault}");

			assert!(Row.Validate().is_err());
		}
	}

	/// A duplicate id is refused: one identity has one owner.
	#[test]
	fn Refuse_Duplicate_Identifiers() {
		let Fault = super::Fn(&[Valid("Same"), Valid("Same")])
			.expect_err("duplicate id refused");

		assert!(Fault.contains("Same") && Fault.contains("twice"), "{Fault}");
	}

	/// The committed declaration table satisfies the shape rules and every
	/// declared row projects to a valid canonical Requirement Container.
	#[test]
	fn Accept_Declared_Requirement_Table_Through_Row_Validation() {
		assert_eq!(Ok::<(), String>(()), super::Fn(Declared));

		for Each in Declared {
			assert!(crate::Carrier::Requirement_From(Each).Validate().is_ok());
		}
	}
}
