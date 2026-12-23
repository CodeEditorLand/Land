//! # LibraryStore::Reference: external reference models, catalogued as rows
//!
//! ## Contract
//!
//! - `Reference` rows `{ ID, Source, Concepts, Family }` MUST catalogue one
//!   external model by id and source name only, naming the informed family.
//! - Rows MUST be declared through `Family!` (`Projection: "references"`); a
//!   reference without id, source or family MUST be refused.
//!
//! ## Limits
//!
//! - Never a machine-local path.
//! - Declaration only; no reference outside the catalogue.

Family! {

	Reference,

	Schema: "Land.Knowledge.Reference/dev",

	Table: Reference,

	Title: "References",

	Projection: "references",

	Field {
		ID: String,

		Source: String,

		Concepts: Vec<String>,

		Family: String,
	},

	Key: |Each: &Type| Each.ID.clone(),

	Defaults: Defaults_Decl(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.ID.is_empty() || Each.Source.is_empty() || Each.Family.is_empty() {
			return Err(String::from(
				"a reference needs an id, a source and a family",
			));
		}

		Ok(())
	},

	Message: "every reference names an id, a source, its concepts and the family it informs",
}

/// The external reference models the store's design borrows from.
fn Defaults_Decl() -> Vec<Type> {
	let Row = |ID:&str, Source:&str, Concepts:&[&str], Family:&str| {
		Type {
			Concepts:S!(Texted_List(Concepts)),

			Family:String::from(Family),

			ID:String::from(ID),

			Source:String::from(Source),
		}
	};

	vec![
		Row(
			"xstate",
			"xstate",
			&["statechart", "actor", "transition", "guard", "final state"],
			"StateFamily",
		),
		Row(
			"spacetime",
			"SpacetimeDB",
			&[
				"table",
				"reducer",
				"subscription",
				"deep-core style",
				"assertions",
			],
			"Reducer",
		),
		Row(
			"effect-ts",
			"effect-ts",
			&["Layer", "Schema", "Service"],
			"Feature",
		),
		Row("oxc", "oxc", &["AST", "Visit", "parser"], "Schema"),
		Row("foldkit", "foldkit", &["model", "update", "view"], "State"),
		Row(
			"tauri-docs",
			"tauri-docs",
			&["window", "command", "state"],
			"Route",
		),
		Row(
			"ratatui",
			"ratatui",
			&["terminal", "widget", "render"],
			"Terminal",
		),
	]
}

/// Families with no external reference model, each with the reason it has none.
/// `Every_Family_Has_A_Reference` accepts a family that names a `Reference`
/// row or appears here with a non-empty reason.
pub const None_Reference:&[(&str, &str)] = &[
	("Capability", "store-internal; no external model"),
	("Boundary", "store-internal; derived from Service/Channel/Proxy/Schema"),
	("Composition", "store-internal; composed from families"),
	("Constraint", "store-internal; constraints a composition must satisfy"),
	(
		"Decision",
		"store-internal; explicit waiver/stub/refusal/mapping records",
	),
	("Substitution", "store-internal; boundary replacement records"),
	("Delta", "store-internal; derived by State::Replay::Fn"),
	("Env", "store-internal; derived from environment files"),
	("Require", "store-internal; derived from Require/*.json"),
	("Policy", "store-internal; policy row recorded as a fact"),
	("Error", "store-internal; no external model"),
	("Step", "store-internal; procedure step of a port"),
	("Host", "store-internal; host adapter of a dispersion"),
	("Host_Entry", "store-internal; artefact placement of a host adapter"),
	("Export", "store-internal; Element-agnostic export declaration"),
	("Dialect", "store-internal; namespaced, versioned export vocabulary"),
	("Proposal", "store-internal; feature proposal text and digest"),
	("Reading", "store-internal; Recurse reading text and digest"),
	(
		"Consumer",
		"store-internal; referrer of a service symbol derived by Rest facts",
	),
	("Event", "scanned from source by Rest facts"),
	(
		"Extension",
		"derived from the pinned upstream extension manifests by Rest",
	),
	(
		"Workaround",
		"store-internal; declared symptoms of improper mechanisms with cause \
		 and retirement",
	),
	(
		"Obligation",
		"store-internal; improper mechanisms that cause a declared workaround",
	),
	(
		"Placement",
		"store-internal; build-time placements applied by Maintain's Place \
		 reducer",
	),
	("ExtensionPoint", "scanned from source by Rest facts"),
	("Hook", "store-internal; declared binding of a reducer to a table write"),
	(
		"Schedule",
		"store-internal; declared trigger of a reducer or procedure at a time",
	),
	(
		"Connection",
		"store-internal; declared edge between two reducers \
		 (Compose/After/Before)",
	),
	(
		"Commitlog",
		"store-internal; append-only record of committed transactions",
	),
	(
		"Freeze",
		"store-internal; constant frozen for a build variant \
		 (Define/Product/Folder/Platform/Exclude/Configure/Substitute)",
	),
	(
		"Lock",
		"store-internal; sealed freeze set of one build variant (count + set \
		 digest)",
	),
	(
		"View",
		"store-internal; read-only derived declaration (reads tables, writes \
		 nothing)",
	),
	(
		"Produced_By",
		"store-internal; producer edge of an artefact (producer, profile, \
		 binary digest, lock digest)",
	),
	(
		"Concept",
		"store-internal; organised store concept (family, source, status, \
		 self-sealing digest)",
	),
	(
		"Column",
		"store-internal; typed column of a declared type (table, name, type, \
		 default, flags, position)",
	),
	(
		"Filter",
		"store-internal; row-level filter declared in the root (id, table, \
		 predicate)",
	),
	(
		"Listener",
		"store-internal; subscription listener (id, table, predicate, view) \
		 with one bundled update per commit",
	),
	(
		"Index",
		"store-internal; index declaration folded from column flags (table, \
		 name, columns, unique)",
	),
	("Keybinding", "scanned from source by Rest facts"),
	("Menu", "scanned from source by Rest facts"),
	("Need", "store-internal; derived from claims"),
	("Position", "store-internal; derived from Family::All"),
	("Reference", "store-internal; this family itself"),
	(
		"Key",
		"store-internal; key inventory derived from the store's own families",
	),
	("Round", "store-internal; loop fixed-point round"),
	("Selection", "store-internal; derived from Composition"),
	(
		"Tree",
		"store-internal; derived by grouping the Module column of source facts",
	),
	(
		"Adapter",
		"store-internal; Element declaration of derive/gate/metric/apply",
	),
	("Candidate", "store-internal; proposal awaiting admission"),
	("Tool", "store-internal; admitted reusable tool"),
	("Session", "store-internal; recorded Console session"),
	("Turn", "store-internal; recorded Console turn"),
	("FactKind", "store-internal; fact-family declaration over the source AST"),
	("Mined", "store-internal; unclaimed AST motif counted by the scan"),
	(
		"Port",
		"store-internal; lifecycle port of an operating procedure (hooks + \
		 machine)",
	),
	("Mechanism", "store-internal; the finite universe of surface mechanisms"),
	(
		"Surface",
		"store-internal; one inventory surface derived from a mechanism",
	),
	("Rule", "store-internal; a rail derived from other rails by a rule"),
	("Probe", "store-internal; a telemetry point gated by a rail"),
	(
		"Host_Contract",
		"store-internal; the host-neutral ports a host provider binds",
	),
	(
		"Host_Provider",
		"store-internal; one host's bindings of the host contract ports",
	),
	(
		"Host_Override",
		"store-internal; a per-port overload of a host provider binding",
	),
	(
		"Host_Substitution",
		"store-internal; a reversible host swap with its verification",
	),
	(
		"Provider",
		"store-internal; one surface's provider kind, handler and state",
	),
	("Transition", "store-internal; a legal provider edge for a surface"),
	(
		"ControlFlow",
		"store-internal; a control-flow template stored as steps and ports",
	),
	(
		"FlowProjection",
		"store-internal; the stored projection of a control-flow template",
	),
	("S2Cell", "store-internal; one S2 cell address in the store"),
	(
		"S2Shape",
		"store-internal; a lexeme shape stored as an S2 path and cover",
	),
	("S2Invocation", "store-internal; one shape invocation stored as an edge"),
	(
		"S2Sequence",
		"store-internal; an ordered invocation sequence stored as an S2 path",
	),
	("S2Flow", "store-internal; a flow stored as a cover of sequences"),
	(
		"S2Link",
		"store-internal; an edge between a file/artifact cell and a shape/flow",
	),
	(
		"HostTemplate",
		"store-internal; a host implementation of a contract as a reversible \
		 template",
	),
	(
		"S2Policy",
		"store-internal; a rail addressed by an S2 cell with an on/off state",
	),
	("Change", "store-internal; journal of landed edits"),
	("Channel", "store-internal; derived IPC channel between services"),
	("Check", "store-internal; declared check and its evaluator"),
	("Command", "scanned from source by Rest facts"),
	("Condition", "scanned from source by Rest facts"),
	("Keys", "store-internal; derived key space"),
	("Machine", "store-internal; declared state machine transitions"),
	("Manifest", "store-internal; derived from rails and selections"),
	("Plan", "store-internal; derivation plan rows"),
	("Proxy", "scanned from source by Rest facts"),
	("Rail", "store-internal; rail state reduced from capabilities and routes"),
	("Receipt", "store-internal; provenance record of a run"),
	("Reduction", "store-internal; reducer event journal"),
	("Requirement", "store-internal; declared requirement and its gate"),
	("Service", "scanned from source by Rest facts"),
	("Subscription", "store-internal; derived subscriber of a rail stop"),
];
