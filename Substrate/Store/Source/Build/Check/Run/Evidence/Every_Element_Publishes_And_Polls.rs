//! # LibraryStore::Build::Check::Run::Evidence::Every_Element_Publishes_And_Polls: every claim's needs are published and poll
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Diagnostic>, String>`: loads the snapshot,
//!   groups claims per Element and runs `Poll::Fn`; reports
//!   `Every_Element_Publishes_And_Polls` with the waiting needs or the poll
//!   error.
//!
//! ## Limits
//!
//! - An unreadable snapshot skips the check.

use std::path::Path;

use super::super::super::super::Diagnostic::Struct as Diagnostic;
use super::super::super::super::One::Fn as One;

/// Every claim's needs are published and poll.
pub fn Fn(Store:&Path) -> Result<Vec<Diagnostic>, String> {
	let mut Out:Vec<Diagnostic> = Vec::new();

	// Every claim in the store has its needs satisfied: Poll answers whether
	// the producer's artefact is published and its bytes still match the
	// record's digest.
	if let Ok(Snapshot) = crate::Foundation::Snapshot::Load::Fn(Store) {
		let mut Elements:Vec<String> =
			Snapshot.Claims.iter().map(|Each| Each.Element.clone()).collect();

		Elements.sort();

		Elements.dedup();

		for Element in Elements {
			let Needs:Vec<crate::Runtime::Poll::Need::Struct> = Snapshot
				.Claims
				.iter()
				.filter(|Each| Each.Element == Element)
				.map(|Each| {
					crate::Runtime::Poll::Need::Struct {
						From:Each.From.as_str(),

						Kind:Each.Kind.as_str(),

						Variant:Each.Variant.as_str(),
					}
				})
				.collect();

			match crate::Runtime::Poll::Fn(Store, &Needs) {
				Ok(Readiness) => {
					if !Readiness.Ready {
						Out.push(One(
							"Every_Element_Publishes_And_Polls",
							&Element,
							"Error",
							&format!(
								"needs not published: {}",
								Readiness.Waiting.join(", ")
							),
						));
					}
				},

				Err(Why) => {
					Out.push(One(
						"Every_Element_Publishes_And_Polls",
						&Element,
						"Error",
						&Why,
					))
				},
			}
		}
	}

	Ok(Out)
}
