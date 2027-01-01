//! # Graph::Vocabulary::Port_Direction: Port_Direction

// The closed direction vocabulary of a cell port.
::Carrier::Define_Closed_Enum!(
	VocabularyPort_Direction,

	Labels = ["in", "out", "inout"],

	In,

	Out,

	InOut
);
