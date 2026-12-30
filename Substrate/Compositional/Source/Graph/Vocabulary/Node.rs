//! # Graph::Vocabulary::Node: Node

/// One node in the connective graph.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Enum {

	Material(String),

	Provider(String),

	Operation(String),

	Assembly(String),

	Cell(String),

	Rail(String),

	Report(String),

	Evidence(String),

	Machine(String),

	Cue(String),

	Guard(String),

	Activation(String),

	Invocation(String),

	Receipt(String),

	Parameter(String),

	Binding(String),

	Check(String),

	Capability(String),

	Composition(String),

	Route(String),

	Manifest(String),

	Error(String),

	Telemetry(String),
}

pub mod Check;

pub mod From_Kind;

pub mod Key;

pub mod Kind;

pub mod Name;

pub mod Parse;

use crate::Graph::Structure::Cell::Struct as Cell;
