//! # Graph::Structure::Cell: Cell

/// Typed body of one graph cell Container row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Body {

	/// Stable identity (usually an ARRT path or a manifest name).
	pub ID:String,

	/// Typed ports borrowed from the fabric.
	pub Ports:Vec<crate::Graph::Structure::Port::Struct>,

	/// Declarative attributes (cfg feature, policy, tags, gate, error code).
	pub Attributes:Vec<crate::Graph::Structure::Attribute::Struct>,

	/// The forward template/body.
	pub Body:String,

	/// The emitted tokens/text/paths/cargo lines.
	pub Bitstream:String,
}

/// Validates one graph cell row body.
pub fn Validate_Cell(Body:&Body) -> Result<(), String> {

	if Body.ID.is_empty() {
		return Err(String::from("cell has no identity"));
	}

	if (|Value:&str| !Evidential::Field::Single_Line::Fn(&Value))(&Body.ID) {
		return Err(String::from(
			"cell identity contains a tab, newline or carriage return",
		));
	}

	if !Evidential::Field::Single_Line::Fn(&Body.Body)

		|| !Evidential::Field::Single_Line::Fn(&Body.Bitstream)

	{
		return Err(format!(
			"cell `{}` body or bitstream contains a tab, newline or carriage return",

			Body.ID
		));
	}

	let mut Ports = BBTreeSet::new();

	for Port in &Body.Ports {
		crate::Graph::Structure::Port::Check::Fn(Port)?;

		if !Ports.insert(Port.Body.Name.as_str()) {
			return Err(format!(
				"cell `{}` repeats port `{}`",

				Body.ID, Port.Body.Name
			));
		}
	}

	let mut Attributes = BBTreeSet::new();

	for Attribute in &Body.Attributes {
		crate::Graph::Structure::Attribute::Check::Fn(Attribute)?;

		if !Attributes.insert(Attribute.Body.Name.as_str()) {
			return Err(format!(
				"cell `{}` repeats attribute `{}`",

				Body.ID, Attribute.Body.Name
			));
		}
	}

	Ok(())
}

::Carrier::Define_Container_Kind!(CellKind, "GraphCell", Body, Validate_Cell);

/// Canonical graph cell Container row alias.
pub type Struct = ::Carrier::Container<CellKind>;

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

use bbtree::unsync::BBTreeSet;
