//! # Carrier::Mirror::Modules: every generated Interface mirror module in order
//!
//! ## Contract
//!
//! - `All()` returns the Container barrel, the eleven Container leaf modules, the
//!   Ontology barrel and the nine Ontology leaf modules in stable order; the
//!   Codegen TypeScriptMirror generator emits one job per returned module.
//!
//! ## Limits
//!
//! - Ordering only; each leaf owns its rows.
//! - `Ontology/SelfSolution.ts` is intentionally absent (Carrier owner and
//!   Common output scrapped); do not register a module for it.

/// Every generated Interface mirror module in stable emission order.
pub fn All() -> Vec<Module> {
	vec![
		super::Container::Barrel::Module(),
		super::Container::Atom::Module(),
		super::Container::Carrier::Module(),
		super::Container::Channel::Module(),
		super::Container::Container::Module(),
		super::Container::Entity::Module(),
		super::Container::Facet::Module(),
		super::Container::Graph::Module(),
		super::Container::Kind::Module(),
		super::Container::Link::Module(),
		super::Container::Measurement::Module(),
		super::Container::Placeholder::Module(),
		super::Ontology::Barrel::Module(),
		super::Ontology::Capabilities::Module(),
		super::Ontology::Classification::Module(),
		super::Ontology::Descriptor::Module(),
		super::Ontology::Identity::Module(),
		super::Ontology::Instances::Module(),
		super::Ontology::Registry::Module(),
		super::Ontology::Relations::Module(),
		super::Ontology::UniversalType::Module(),
		super::Ontology::Validation::Module(),
	]
}

use crate::Mirror::Model::Module;
