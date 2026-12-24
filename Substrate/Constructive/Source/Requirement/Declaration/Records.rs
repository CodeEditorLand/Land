//! # Constructive::Requirement::Declaration::Records: project the declaration to rows
//!
//! ## Contract
//!
//! - `Fn()` returns one `Store::Projection::Requirement::Type` per declared
//!   spec with a
//!   non-empty subject and gate, in declaration order.

use Store::Projection::Requirement;

use super::Table::Spec::Const as Spec;

/// The requirement records for this declaration.
pub fn Fn() -> Vec<Requirement::Type> {
	B!(
		Spec
			|> Iterate
			|> Filtered(|Each| {
				!Each.Subject.trim().is_empty()

					&& !Each.Gate.trim().is_empty()
			})
			|> Map(|Each| {
				Requirement::Type {
					Element:String::from("Build"),

					ID:Each.ID.to_string(),

					Subject:Each.Subject.to_string(),

					Predicate:Each.Predicate.to_string(),

					Expected:Each.Expected.to_string(),

					Gate:Each.Gate.to_string(),

					Source:String::from("plan:Build:Requirement"),

					Status:String::from("Declared"),
				}
			})
			|> Collect
	)
}
