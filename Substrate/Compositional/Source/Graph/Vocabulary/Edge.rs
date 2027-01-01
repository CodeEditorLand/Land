//! # Graph::Vocabulary::Edge: Edge

// Closed edge vocabulary: one typed edge between two nodes.
::Carrier::Define_Closed_Enum!(
	VocabularyEdge,

	Labels = [
		"requires",

		"provides",

		"binds",

		"activates",

		"guards",

		"protects",

		"uses",

		"subscribes",

		"emits",

		"derives",

		"evidences",

		"owns",

		"borrows",

		"selects",

		"includes",

		"excludes",

		"reconciles"
	],

	Requires,

	Provides,

	Binds,

	Activates,

	Guards,

	Protects,

	Uses,

	Subscribes,

	Emits,

	Derives,

	Evidences,

	Owns,

	Borrows,

	Selects,

	Includes,

	Excludes,

	Reconciles
);
