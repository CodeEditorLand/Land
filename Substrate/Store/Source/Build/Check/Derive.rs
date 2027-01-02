//! # LibraryStore::Build::Check::Derive: derive the check rows from every registered family: check, message, reads, severity and subject

pub fn Fn() -> Vec<Type> {
	crate::Foundation::Family::All::Fn()
		.into_iter()
		.map(|Each| {
			Type {
				ID: Each.Check(),

				Message: Each.Message(),

				Reads: Each.Reads(),

				Severity: String::from("Error"),

				Subject: Each.Subject(),
			}
		})
		.collect()
}

use super::*;
