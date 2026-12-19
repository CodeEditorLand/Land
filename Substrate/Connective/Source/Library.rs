//! # Connective: the facade over the composition graph
//!
//! ## Contract
//!
//! - `Connective` MUST re-export the graph
//!   (`Node`/`Edge`/`Connection`/`Connective`/`Port`) from
//!   `Compositional::Graph`, the regime/build modules and exported macros from
//!   `Compositional`, and `Activation` from `Operational`.
//! - Callers MAY keep using `Connective::*`; the owners are `Compositional` and
//!   `Operational`.
//!
//! ## Limits
//!
//! - No independent implementation here; no store, Element or runtime service.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

pub use Compositional::{
	Build,
	Cfg,
	Element_Assembly,
	Element_Assembly_Test,
	Environment,
	Fatal,
	Graph::*,
	Internal,
	Keyed,
	Ladder,
	Logged,
	Lookup,
	Names,
	Panicked,
	Recover,
	Refused,
	Regime,
	Routes,
	Trigger,
};
pub use Operational::Activation;
