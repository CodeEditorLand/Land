//! # Graph::Structure::Cell: Cell

/// The FPGA-like unit: identity, ports, attributes, body and emitted bitstream.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StructureCell {
	/// Stable identity (usually an ARRT path or a manifest name).
	pub ID:String,

	/// Typed ports borrowed from the fabric.
	pub Ports:Vec<Port_Struct>,

	/// Declarative attributes (cfg feature, policy, tags, gate, error code).
	pub Attributes:Vec<Attribute_Struct>,

	/// The forward template/body.
	pub Body:String,

	/// The emitted tokens/text/paths/cargo lines.
	pub Bitstream:String,
}

pub mod Attribute;

pub mod Check;

pub mod Digest;

pub mod Empty;

pub mod Has_Attribute;

pub mod Has_Port;

pub mod New;

pub mod Normalise;

pub mod Parse;

pub mod Port;

pub mod Ports_Of;

pub mod Text;

use crate::Graph::Structure::{
	Attribute::StructureAttribute as Attribute_Struct,
	Port::StructurePort as Port_Struct,
};
