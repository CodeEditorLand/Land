//! # Eliminate::Stage::TypeScript::Analysis::CollectHazards: collect every write target and binding declaration

/// Collect every write target and every binding declaration in the program.
pub(in crate::Stage::TypeScript) fn Fn(
	Semantic: &Semantic<'_>,
) -> Hazards::AnalysisHazards {
	let Scoping = Semantic.scoping();

	let Nodes = Semantic.nodes();

	let mut Writes: Vec<(String, Span)> = Vec::new();

	let mut Bindings: Vec<(String, Span)> = Vec::new();

	let mut Refs: Vec<(String, Span)> = Vec::new();

	for SymbolId in Scoping.symbol_ids() {
		let Name = Scoping.symbol_name(SymbolId).to_string();

		Bindings.push((
			Name.clone(),
			Nodes.get_node(Scoping.symbol_declaration(SymbolId)).span(),
		));

		for ReferenceID in Scoping.get_resolved_reference_ids(SymbolId) {
			let Reference = Scoping.get_reference(*ReferenceID);

			let Span = Semantic.reference_span(Reference);

			Refs.push((Name.clone(), Span));

			match Reference.is_write() {
				true => Writes.push((Name.clone(), Span)),

				false => {},
			}
		}
	}

	for (Name, References) in Scoping.root_unresolved_references().iter() {
		for ReferenceID in References.iter() {
			let Reference = Scoping.get_reference(*ReferenceID);

			let Span = Semantic.reference_span(Reference);

			Refs.push((Name.to_string(), Span));

			match Reference.is_write() {
				true => Writes.push((Name.to_string(), Span)),

				false => {},
			}
		}
	}

	Hazards::AnalysisHazards { Writes, Bindings, Refs }
}

use Syntactic::TypeScript::Oxc::{GetSpan, Semantic::Semantic, Span};

use super::Hazards;
