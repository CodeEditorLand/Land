//! # Carrier::Mirror::Container::Barrel: mirror rows for Interface/Container.ts
//!
//! ## Contract
//!
//! - `Module()` returns the typed mirror row for
//!   `Element/Common/TypeScript/Interface/Container.ts`, the Container barrel
//!   re-exporting each leaf module in stable order.
//!
//! ## Limits
//!
//! - Rows only; no emission or file I/O.

/// The `Interface/Container.ts` barrel mirror row.
pub fn Module() -> Model::Module {
	Model::Module {
		Path: "Element/Common/TypeScript/Interface/Container.ts",
		Header: r#"/**
 * # Common/TypeScript/Interface/Container: canonical Container/Carrier algebra barrel.
 *
 * @module Interface/Container
 *
 * ## Contract
 *
 * - One canonical TypeScript owner for Carrier<S: Sort>, Entity, Container/Notice/
 *   Row, Link<R>/Edge<R>, Facet/Facets, Channel, Placeholder, Atom, Universe,
 *   ContainerGraph and Container measurement types.
 * - Mirrors Common::Notice in Rust (one generic row, aliases only); consumers
 *   import runtime helpers from @codeeditorland/common/Target/Function/Container.js
 *   and type-only declarations from this barrel.
 * - The Canonical Type Ontology layer (Interface/Ontology.ts) derives from this
 *   owner; it is not a parallel root.
 *
 * ## Limits
 *
 * - Type declarations and closed label constants only; no runtime row state.
 */"#,
		Imports: vec![],
		Declarations: vec![
			Model::Declaration::Export_All { From: "./Container/Atom.js" },
			Model::Declaration::Export_All { From: "./Container/Carrier.js" },
			Model::Declaration::Export_All { From: "./Container/Channel.js" },
			Model::Declaration::Export_All { From: "./Container/Container.js" },
			Model::Declaration::Export_All { From: "./Container/Entity.js" },
			Model::Declaration::Export_All { From: "./Container/Facet.js" },
			Model::Declaration::Export_All { From: "./Container/Graph.js" },
			Model::Declaration::Export_All { From: "./Container/Kind.js" },
			Model::Declaration::Export_All { From: "./Container/Link.js" },
			Model::Declaration::Export_All { From: "./Container/Measurement.js" },
			Model::Declaration::Export_All { From: "./Container/Placeholder.js" },
		],
	}
}

use crate::Mirror::Model;
