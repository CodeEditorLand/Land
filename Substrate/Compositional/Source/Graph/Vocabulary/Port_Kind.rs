//! # Graph::Vocabulary::Port_Kind: Port_Kind

// The closed vocabulary of what a cell port carries.
::Carrier::Define_Closed_Enum!(
	VocabularyPort_Kind,

	Labels = ["fact", "token", "env", "path", "attribute", "error", "telemetry"],

	Fact,

	Token,

	Env,

	Path,

	Attribute,

	Error,

	Telemetry
);
