//! # Graph::Vocabulary::Node::From_Kind: Node::From_Kind

impl Node {
	/// Build the variant from its kind literal and payload.
	pub fn From_Kind(Kind:&str, Name:&str) -> Option<Self> {
		match Kind {
			"material" => Some(Self::Material(Name.to_string())),

			"provider" => Some(Self::Provider(Name.to_string())),

			"operation" => Some(Self::Operation(Name.to_string())),

			"assembly" => Some(Self::Assembly(Name.to_string())),

			"cell" => Some(Self::Cell(Name.to_string())),

			"rail" => Some(Self::Rail(Name.to_string())),

			"report" => Some(Self::Report(Name.to_string())),

			"evidence" => Some(Self::Evidence(Name.to_string())),

			"machine" => Some(Self::Machine(Name.to_string())),

			"cue" => Some(Self::Cue(Name.to_string())),

			"guard" => Some(Self::Guard(Name.to_string())),

			"activation" => Some(Self::Activation(Name.to_string())),

			"invocation" => Some(Self::Invocation(Name.to_string())),

			"receipt" => Some(Self::Receipt(Name.to_string())),

			"parameter" => Some(Self::Parameter(Name.to_string())),

			"binding" => Some(Self::Binding(Name.to_string())),

			"check" => Some(Self::Check(Name.to_string())),

			"capability" => Some(Self::Capability(Name.to_string())),

			"composition" => Some(Self::Composition(Name.to_string())),

			"route" => Some(Self::Route(Name.to_string())),

			"manifest" => Some(Self::Manifest(Name.to_string())),

			"error" => Some(Self::Error(Name.to_string())),

			"telemetry" => Some(Self::Telemetry(Name.to_string())),

			_ => None,
		}
	}
}

use super::VocabularyNode as Node;
