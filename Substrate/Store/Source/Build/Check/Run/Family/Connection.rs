//! # LibraryStore::Build::Check::Run::Family::Connection: connections name real reducers and stay acyclic
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Diagnostic>, String>`: reports
//!   `Every_Connection_Names_A_Reducer` for an endpoint that is not a known
//!   reducer, and `Connection_Acyclic` when the connection edges have a cycle
//!   (mechanism: Kahn topological count).
//!
//! ## Limits
//!
//! - Reads the `Connection` and `Reducer` rows.

/// Connections name real reducers and stay acyclic.
pub fn Fn(Store: &Path) -> Result<Vec<Diagnostic>, String> {
	let mut Out: Vec<Diagnostic> = Vec::new();

	let Reducers = S!(crate::Flow::Reducer::Read(Store) |> Default);

	// A connection is an edge between two registered reducers; an edge naming
	// a reducer nothing declares fails only when someone reads it.
	let Connections = S!(crate::Flow::Connection::Read(Store) |> Default);

	let Known_Reducers: bbtree::unsync::BBTreeSet<String> =
		match Reducers.is_empty() {
			true => {
				crate::Flow::Reducer::Defaults()
					.into_iter()
					.map(|Each| Each.ID)
					.collect()
			},

			false => Reducers.iter().map(|Each| Each.ID.clone()).collect(),
		};

	for Each in &Connections {
		for End in [Each.From.as_str(), Each.To.as_str()] {
			if !Known_Reducers.contains(End) {
				Out.push(One(
					"Every_Connection_Names_A_Reducer",
					&Each.ID,
					"Error",
					&format!(
						"connection names reducer `{End}` that does not exist"
					),
				));
			}
		}
	}

	// A cycle over the declared edges is a loop with no fixed point, even when
	// the Reads/Writes graph the cascade orders is acyclic.
	let mut Edges: bbtree::unsync::BBTreeMap<String, Vec<String>> =
		bbtree::unsync::BBTreeMap::new();

	let mut Nodes: bbtree::unsync::BBTreeSet<String> =
		bbtree::unsync::BBTreeSet::new();

	for Each in &Connections {
		Edges.entry(Each.From.clone()).or_default().push(Each.To.clone());

		Nodes.insert(Each.From.clone());

		Nodes.insert(Each.To.clone());
	}

	let mut Incoming: bbtree::unsync::BBTreeMap<String, usize> =
		Nodes.iter().map(|Each| (Each.clone(), 0)).collect();

	for To in Edges.values().flatten() {
		match Incoming.get_mut(To) {
			Some(Count) => {
				*Count += 1;
			},

			None => {},
		}
	}

	let mut Ready: Vec<String> = Incoming
		.iter()
		.filter(|(_, Count)| **Count == 0)
		.map(|(Name, _)| Name.clone())
		.collect();

	let mut Seen = 0usize;

	while let Some(Name) = Ready.pop() {
		Seen += 1;

		match Edges.get(&Name) {
			Some(Tos) => {
				for To in Tos {
					match Incoming.get_mut(To) {
						Some(Count) => {
							*Count -= 1;

							if *Count == 0 {
								Ready.push(To.clone());
							}
						},

						None => {},
					}
				}
			},

			None => {},
		}
	}

	if Seen < Nodes.len() {
		let Cyclic: Vec<String> = Incoming
			.iter()
			.filter(|(_, Count)| **Count > 0)
			.map(|(Name, _)| Name.clone())
			.collect();

		Out.push(One(
			"Connection_Acyclic",
			"Connection",
			"Error",
			&format!(
				"connection graph has a cycle among: {}",
				Cyclic.join(", ")
			),
		));
	}

	Ok(Out)
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;

use super::super::super::super::{
	Diagnostic::CheckDiagnostic as Diagnostic,
	One::Fn as One,
};
