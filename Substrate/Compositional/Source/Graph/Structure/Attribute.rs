//! # Graph::Structure::Attribute: Attribute

/// Typed body of one cell attribute Container row.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Body {
	/// The attribute name.
	pub Name: String,

	/// The attribute value.
	pub Value: String,
}

/// Validates one cell attribute row body.
pub fn Validate_Attribute(Body: &Body) -> Result<(), String> {
	if Body.Name.is_empty() {
		return Err(String::from("cell attribute has no name"));
	}

	if !Evidential::Field::Single_Line::Fn(&Body.Name)
		|| !Evidential::Field::Single_Line::Fn(&Body.Value)
	{
		return Err(format!(
			"cell attribute `{}` contains a tab, newline or carriage return",
			Body.Name
		));
	}

	Ok(())
}

::Carrier::Define_Container_Kind!(
	AttributeKind,
	"GraphAttribute",
	Body,
	Validate_Attribute
);

/// Canonical cell attribute Container row alias.
pub type Struct = ::Carrier::Container<AttributeKind>;

pub mod Check;

pub mod New;

pub mod Parse;

pub mod Text;
