//! # Graph::Vocabulary::Node::Kind: Node::Kind

impl Node {
	/// The variant's declared literal.
	pub fn Kind(&self) -> &'static str {
		match self {
			Self::Material(..) => "material",

			Self::Provider(..) => "provider",

			Self::Operation(..) => "operation",

			Self::Assembly(..) => "assembly",

			Self::Cell(..) => "cell",

			Self::Rail(..) => "rail",

			Self::Report(..) => "report",

			Self::Evidence(..) => "evidence",

			Self::Machine(..) => "machine",

			Self::Cue(..) => "cue",

			Self::Guard(..) => "guard",

			Self::Activation(..) => "activation",

			Self::Invocation(..) => "invocation",

			Self::Receipt(..) => "receipt",

			Self::Parameter(..) => "parameter",

			Self::Binding(..) => "binding",

			Self::Check(..) => "check",

			Self::Capability(..) => "capability",

			Self::Composition(..) => "composition",

			Self::Route(..) => "route",

			Self::Manifest(..) => "manifest",

			Self::Error(..) => "error",

			Self::Telemetry(..) => "telemetry",
		}
	}
}

use super::VocabularyNode as Node;
