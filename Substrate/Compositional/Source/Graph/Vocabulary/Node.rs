//! # Graph::Vocabulary::Node: Node

// Closed node-kind vocabulary for one connective graph node.
::Carrier::Define_Closed_Module!(
	VocabularyNodeKind,

	Labels = [
		"material",

		"provider",

		"operation",

		"assembly",

		"cell",

		"rail",

		"report",

		"evidence",

		"machine",

		"cue",

		"guard",

		"activation",

		"invocation",

		"receipt",

		"parameter",

		"binding",

		"check",

		"capability",

		"composition",

		"route",

		"manifest",

		"error",

		"telemetry"
	],

	Material,

	Provider,

	Operation,

	Assembly,

	Cell,

	Rail,

	Report,

	Evidence,

	Machine,

	Cue,

	Guard,

	Activation,

	Invocation,

	Receipt,

	Parameter,

	Binding,

	Check,

	Capability,

	Composition,

	Route,

	Manifest,

	Error,

	Telemetry
);

/// Typed body of one graph node Container row.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Body {

	/// The node class.
	pub Kind:VocabularyNodeKind::Enum,

	/// The node's name, independent of its kind.
	pub Name:String,
}

/// Validates one graph node row body.
pub fn Validate_Node(Body:&Body) -> Result<(), String> {

	if Body.Name.is_empty() {
		return Err(format!(
			"backplane node of kind `{}` has no name",

			Body.Kind.As_Str()
		));
	}

	if Body.Name.contains(':') || Body.Name.contains('|') {
		return Err(format!(
			"backplane node of kind `{}` contains a key delimiter",

			Body.Kind.As_Str()
		));
	}

	if !Evidential::Field::Single_Line::Fn(&Body.Name) {
		return Err(format!(
			"backplane node of kind `{}` contains a tab, newline or \
			 carriage return",
			Body.Kind.As_Str()
		));
	}

	Ok(())
}

::Carrier::Define_Container_Kind!(NodeKind, "GraphNode", Body, Validate_Node);

/// Canonical graph node Container row alias.
pub type Struct = ::Carrier::Container<NodeKind>;

pub mod Check;

pub mod From_Kind;

pub mod Key;

pub mod Kind;

pub mod Name;

pub mod Parse;
