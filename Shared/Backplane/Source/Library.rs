//! # Backplane: the FPGA-like connective substrate
//!
//! ## What this is
//!
//! The typed graph shared by Factory, Store, Materia assemblies and the build
//! shim: `Node` is a material, provider, operation, assembly, cell, rail,
//! report, evidence, machine, cue, guard, activation, invocation, receipt,
//! parameter, binding, check, capability, composition, route or manifest;
//! `Connection` is a typed edge between two nodes; `Backplane` is the folded,
//! canonical graph with one stable digest.
//!
//! A `Cell` is the FPGA-like unit: typed `Port`s, `Attribute`s, a `Body` and
//! the emitted `Bitstream`. Cells own their state and borrow their ports; the
//! graph is compiled and folded at build time, not interpreted at run time.
//!
//! ## Why it exists
//!
//! The build wires its parts together as one graph: declarations become
//! nodes and typed connections, folded once into a canonical digest so the
//! same inputs always yield the same bytes.
//!
//! ## What it refuses
//!
//! - A duplicate node or connection after folding: the fold deduplicates, and
//!   `Fold` reports a cycle rather than emitting a non-terminating closure.
//! - A runtime registry or interpreter: this crate is data and pure fold only.
//! - A non-deterministic digest: nodes and connections are sorted by their
//!   canonical key before hashing; no timestamps or iteration-order input.

pub mod Build;

pub mod Environment;

pub mod Cfg;

pub mod Activation;

use std::collections::{BTreeMap, BTreeSet};

/// A stable hex digest of canonical backplane text.
pub type Digest = String;

/// One node in the connective graph.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Node {

	Material(String),

	Provider(String),

	Operation(String),

	Assembly(String),

	Cell(String),

	Rail(String),

	Report(String),

	Evidence(String),

	Machine(String),

	Cue(String),

	Guard(String),

	Activation(String),

	Invocation(String),

	Receipt(String),

	Parameter(String),

	Binding(String),

	Check(String),

	Capability(String),

	Composition(String),

	Route(String),

	Manifest(String),

	Error(String),

	Telemetry(String),
}

impl Node {

	/// The node kind, one lowercase word.
	pub fn Kind(&self) -> &'static str {
		match self {
			Node::Material(_) => "material",

			Node::Provider(_) => "provider",

			Node::Operation(_) => "operation",

			Node::Assembly(_) => "assembly",

			Node::Cell(_) => "cell",

			Node::Rail(_) => "rail",

			Node::Report(_) => "report",

			Node::Evidence(_) => "evidence",

			Node::Machine(_) => "machine",

			Node::Cue(_) => "cue",

			Node::Guard(_) => "guard",

			Node::Activation(_) => "activation",

			Node::Invocation(_) => "invocation",

			Node::Receipt(_) => "receipt",

			Node::Parameter(_) => "parameter",

			Node::Binding(_) => "binding",

			Node::Check(_) => "check",

			Node::Capability(_) => "capability",

			Node::Composition(_) => "composition",

			Node::Route(_) => "route",

			Node::Manifest(_) => "manifest",

			Node::Error(_) => "error",

			Node::Telemetry(_) => "telemetry",
		}
	}

	/// The node's name, independent of its kind.
	pub fn Name(&self) -> &str {
		match self {
			Node::Material(Name)

			| Node::Provider(Name)

			| Node::Operation(Name)

			| Node::Assembly(Name)

			| Node::Cell(Name)

			| Node::Rail(Name)

			| Node::Report(Name)

			| Node::Evidence(Name)

			| Node::Machine(Name)

			| Node::Cue(Name)

			| Node::Guard(Name)

			| Node::Activation(Name)

			| Node::Invocation(Name)

			| Node::Receipt(Name)

			| Node::Parameter(Name)

			| Node::Binding(Name)

			| Node::Check(Name)

			| Node::Capability(Name)

			| Node::Composition(Name)

			| Node::Route(Name)

			| Node::Manifest(Name)

			| Node::Error(Name)

			| Node::Telemetry(Name) => Name,
		}
	}

	/// The canonical key used for ordering and hashing.
	pub fn Key(&self) -> String { format!("{}:{}", self.Kind(), self.Name()) }

	/// Check that the node has a non-empty name without key delimiters.
	pub fn Check(&self) -> Result<(), String> {
		if self.Name().is_empty() {
			return Err(format!(
				"backplane node of kind `{}` has no name",

				self.Kind()
			));
		}

		let Name = self.Name();

		if Name.contains(':') || Name.contains('|') {
			return Err(format!(
				"backplane node of kind `{}` contains a key delimiter",

				self.Kind()
			));
		}

		if !::Report::Single_Line(&Name)

		{
			return Err(format!(
				"backplane node of kind `{}` contains a tab, newline or \
				 carriage return",
				self.Kind()
			));
		}

		Ok(())
	}

	/// Parse a node from `kind:name`, the same form `Key` emits.
	pub fn Parse(Text:&str) -> Option<Self> {
		let (Kind, Name) = Text.split_once(':')?;

		if Name.is_empty() {
			return None;
		}

		let Name = Name.to_string();

		match Kind {
			"material" => Some(Node::Material(Name)),

			"provider" => Some(Node::Provider(Name)),

			"operation" => Some(Node::Operation(Name)),

			"assembly" => Some(Node::Assembly(Name)),

			"cell" => Some(Node::Cell(Name)),

			"rail" => Some(Node::Rail(Name)),

			"report" => Some(Node::Report(Name)),

			"evidence" => Some(Node::Evidence(Name)),

			"machine" => Some(Node::Machine(Name)),

			"cue" => Some(Node::Cue(Name)),

			"guard" => Some(Node::Guard(Name)),

			"activation" => Some(Node::Activation(Name)),

			"invocation" => Some(Node::Invocation(Name)),

			"receipt" => Some(Node::Receipt(Name)),

			"parameter" => Some(Node::Parameter(Name)),

			"binding" => Some(Node::Binding(Name)),

			"check" => Some(Node::Check(Name)),

			"capability" => Some(Node::Capability(Name)),

			"composition" => Some(Node::Composition(Name)),

			"route" => Some(Node::Route(Name)),

			"manifest" => Some(Node::Manifest(Name)),

			"error" => Some(Node::Error(Name)),

			"telemetry" => Some(Node::Telemetry(Name)),

			_ => None,
		}
	}
}

/// One typed edge between two nodes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Edge {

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

	Reconciles,
}

impl Edge {

	/// The edge's spelling in the canonical graph.
	pub fn Name(self) -> &'static str {
		match self {
			Edge::Requires => "requires",

			Edge::Provides => "provides",

			Edge::Binds => "binds",

			Edge::Activates => "activates",

			Edge::Guards => "guards",

			Edge::Protects => "protects",

			Edge::Uses => "uses",

			Edge::Subscribes => "subscribes",

			Edge::Emits => "emits",

			Edge::Derives => "derives",

			Edge::Evidences => "evidences",

			Edge::Owns => "owns",

			Edge::Borrows => "borrows",

			Edge::Selects => "selects",

			Edge::Includes => "includes",

			Edge::Excludes => "excludes",

			Edge::Reconciles => "reconciles",
		}
	}

	/// Parse an edge kind from its lowercase name.
	pub fn Parse(Name:&str) -> Option<Self> {
		match Name {
			"requires" => Some(Edge::Requires),

			"provides" => Some(Edge::Provides),

			"binds" => Some(Edge::Binds),

			"activates" => Some(Edge::Activates),

			"guards" => Some(Edge::Guards),

			"protects" => Some(Edge::Protects),

			"uses" => Some(Edge::Uses),

			"subscribes" => Some(Edge::Subscribes),

			"emits" => Some(Edge::Emits),

			"derives" => Some(Edge::Derives),

			"evidences" => Some(Edge::Evidences),

			"owns" => Some(Edge::Owns),

			"borrows" => Some(Edge::Borrows),

			"selects" => Some(Edge::Selects),

			"includes" => Some(Edge::Includes),

			"excludes" => Some(Edge::Excludes),

			"reconciles" => Some(Edge::Reconciles),

			_ => None,
		}
	}

	/// Every edge kind.
	pub fn All() -> [Self; 17] {
		[
			Edge::Requires,

			Edge::Provides,

			Edge::Binds,

			Edge::Activates,

			Edge::Guards,

			Edge::Protects,

			Edge::Uses,

			Edge::Subscribes,

			Edge::Emits,

			Edge::Derives,

			Edge::Evidences,

			Edge::Owns,

			Edge::Borrows,

			Edge::Selects,

			Edge::Includes,

			Edge::Excludes,

			Edge::Reconciles,
		]
	}
}

/// One directed, typed connection.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Connection {

	/// The source node.
	pub From:Node,

	/// The edge kind.
	pub Edge:Edge,

	/// The destination node.
	pub To:Node,
}

impl Connection {

	/// Build one connection.
	pub fn New(From:Node, Edge:Edge, To:Node) -> Self {
		Self { From, Edge, To }
	}

	/// The canonical key used for ordering and hashing.
	pub fn Key(&self) -> String {
		format!("{}|{}|{}", self.From.Key(), self.Edge.Name(), self.To.Key())
	}

	/// Parse a connection from the canonical key form.
	pub fn Parse(Text:&str) -> Option<Self> {
		let mut Parts = Text.split('|');

		let From = Node::Parse(Parts.next()?)?;

		let Edge = Edge::Parse(Parts.next()?)?;

		let To = Node::Parse(Parts.next()?)?;

		if Parts.next().is_some() {
			return None;
		}

		Some(Self::New(From, Edge, To))
	}

	/// Check that both endpoints are valid nodes.
	pub fn Check(&self) -> Result<(), String> {
		self.From.Check()?;

		self.To.Check()?;

		Ok(())
	}
}

/// A reason the fold refused the graph.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fold_Error {

	/// A node has no name.
	Unnamed(String),

	/// A connection names a node that is not in the graph.
	Dangling(String),

	/// Canonical graph text could not be parsed.
	Malformed(String),

	/// A cycle was found; the nodes are the cycle in traversal order.
	Cycle(Vec<String>),
}

impl Fold_Error {

	/// One-line description of the fold failure.
	pub fn Text(&self) -> String {
		match self {
			Fold_Error::Unnamed(What) => format!("node has no name: {What}"),

			Fold_Error::Dangling(What) => {
				format!("connection names a missing node: {What}")
			},

			Fold_Error::Malformed(Line) => format!("malformed graph line: {Line}"),

			Fold_Error::Cycle(Nodes) => {
				format!("graph cycle: {}", Nodes.join(" -> "))
			},
		}
	}
}

impl std::fmt::Display for Fold_Error {

	fn fmt(&self, Formatter:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		Formatter.write_str(&self.Text())
	}
}

impl std::error::Error for Fold_Error {}

/// Fold one assembly graph: an assembly node uses every named material and
/// connects to a provider node for each required and provided key.
pub fn Assembly_Graph(
	Assembly:&str,

	Materials:&[String],

	Requires:&[String],

	Provides:&[String],

	Providers:&[(String, String)],
) -> Result<Backplane, Fold_Error> {

	let mut Nodes = vec![Node::Assembly(Assembly.to_string())];

	let mut Connections = Vec::new();

	for Each in Materials {
		Nodes.push(Node::Material(Each.clone()));

		Connections.push(Connection::New(
			Node::Assembly(Assembly.to_string()),

			Edge::Uses,

			Node::Material(Each.clone()),
		));
	}

	for (Provider, Material) in Providers {
		Nodes.push(Node::Provider(Provider.clone()));

		Connections.push(Connection::New(
			Node::Assembly(Assembly.to_string()),

			Edge::Uses,

			Node::Provider(Provider.clone()),
		));

		Connections.push(Connection::New(
			Node::Provider(Provider.clone()),

			Edge::Provides,

			Node::Material(Material.clone()),
		));
	}

	for Key in Requires {
		Nodes.push(Node::Provider(Key.clone()));

		Connections.push(Connection::New(
			Node::Assembly(Assembly.to_string()),

			Edge::Requires,

			Node::Provider(Key.clone()),
		));
	}

	for Key in Provides {
		Nodes.push(Node::Provider(Key.clone()));

		Connections.push(Connection::New(
			Node::Assembly(Assembly.to_string()),

			Edge::Provides,

			Node::Provider(Key.clone()),
		));
	}

	Backplane::Fold(Nodes, Connections)
}

/// The folded graph: unique sorted nodes, unique sorted connections and one
/// stable digest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Backplane {

	/// Every node, sorted by canonical key.
	pub Nodes:Vec<Node>,

	/// Every connection, sorted by canonical key.
	pub Connections:Vec<Connection>,

	/// The digest of the canonical graph text.
	pub Digest:Digest,
}

impl Backplane {

	/// Build and fold a graph. Order of inputs does not change the output.
	pub fn Fold(
		Nodes:Vec<Node>,

		Connections:Vec<Connection>,
	) -> Result<Self, Fold_Error> {
		let mut Nodes = Nodes;

		Nodes.sort_by_key(|Each| Each.Key());

		Nodes.dedup();

		for Node in &Nodes {
			if let Err(Why) = Node.Check() {
				return Err(Fold_Error::Unnamed(Why));
			}
		}

		let mut Connections = Connections;

		Connections.sort_by_key(|Each| Each.Key());

		Connections.dedup();

		for Connection in &Connections {
			if !Nodes.contains(&Connection.From) {
				return Err(Fold_Error::Dangling(Connection.From.Key()));
			}

			if !Nodes.contains(&Connection.To) {
				return Err(Fold_Error::Dangling(Connection.To.Key()));
			}
		}

		if let Some(Cycle) = Find_Cycle(&Nodes, &Connections) {
			return Err(Fold_Error::Cycle(Cycle));
		}

		let Text = Canonical(&Nodes, &Connections);

		let Digest = Digest_Of(&Text);

		Ok(Self { Nodes, Connections, Digest })
	}

	/// Parse canonical graph text back into a folded graph.
	pub fn Parse(Text:&str) -> Result<Self, Fold_Error> {
		let mut Nodes = Vec::new();

		let mut Connections = Vec::new();

		for Line in Text.lines() {
			if Line.is_empty() {
				continue;
			}

			let (Tag, Body) = Line
				.split_once(char::from(9))
				.ok_or_else(|| Fold_Error::Malformed(Line.to_string()))?;

			match Tag {
				"node" => {
					let Node = Node::Parse(Body).ok_or_else(|| {
						Fold_Error::Malformed(Line.to_string())
					})?;

					Nodes.push(Node);
				},

				"edge" => {
					let Connection =
						Connection::Parse(Body).ok_or_else(|| {
							Fold_Error::Malformed(Line.to_string())
						})?;

					Connections.push(Connection);
				},

				_ => return Err(Fold_Error::Malformed(Line.to_string())),
			}
		}

		Self::Fold(Nodes, Connections)
	}

	/// The node with the given canonical key, when present.
	pub fn Find(&self, Key:&str) -> Option<&Node> {
		self.Nodes.iter().find(|Each| Each.Key() == Key)
	}

	/// Whether a node is present.
	pub fn Has(&self, Node:&Node) -> bool {
		self.Nodes.iter().any(|Each| Each == Node)
	}

	/// The canonical graph text that the digest covers.
	pub fn Text(&self) -> String { Canonical(&self.Nodes, &self.Connections) }

	/// Whether the stored digest matches the canonical graph text.
	pub fn Check_Digest(&self) -> bool {
		self.Digest == Digest_Of(&self.Text())
	}

	/// Every connection whose source is the node.
	pub fn Out(&self, Node:&Node) -> Vec<&Connection> {
		self.Connections.iter().filter(|Each| &Each.From == Node).collect()
	}

	/// Every connection whose destination is the node.
	pub fn In(&self, Node:&Node) -> Vec<&Connection> {
		self.Connections.iter().filter(|Each| &Each.To == Node).collect()
	}

	/// The nodes directly connected to a node by any edge.
	pub fn Neighbors(&self, Node:&Node) -> Vec<&Node> {
		let mut Out = Vec::new();

		for Each in &self.Connections {
			let Target = if &Each.From == Node {
				Some(&Each.To)
			} else if &Each.To == Node {
				Some(&Each.From)
			} else {
				None
			};

			if let Some(Target) = Target {
				if !Out.iter().any(|Existing:&&Node| *Existing == Target) {
					Out.push(Target);
				}
			}
		}

		Out
	}

	/// The transitive dependency closure of a node: the node itself plus every
	/// node reachable from it through `Requires`, `Uses`, `Includes` or
	/// `Provides` edges.
	pub fn Closure(&self, Start:&Node) -> Vec<Node> {
		let mut Seen = vec![Start.clone()];

		let mut Index = 0;

		while Index < Seen.len() {
			let Current = Seen[Index].clone();

			Index += 1;

			for Each in &self.Connections {
				if Each.From != Current {
					continue;
				}

				if !matches!(
					Each.Edge,
					Edge::Requires | Edge::Uses | Edge::Includes | Edge::Provides
				) {
					continue;
				}

				if !Seen.iter().any(|Known| Known == &Each.To) {
					Seen.push(Each.To.clone());
				}
			}
		}

		Seen
	}

	/// The union of two graphs: nodes and connections folded together.
	pub fn Merge(&self, Other:&Self) -> Result<Self, Fold_Error> {
		let mut Nodes = self.Nodes.clone();

		Nodes.extend(Other.Nodes.iter().cloned());

		let mut Connections = self.Connections.clone();

		Connections.extend(Other.Connections.iter().cloned());

		Self::Fold(Nodes, Connections)
	}

	/// Nodes with no incoming connection.
	pub fn Roots(&self) -> Vec<&Node> {
		self.Nodes
			.iter()
			.filter(|Each| self.In(Each).is_empty())
			.collect()
	}

	/// Nodes with no outgoing connection.
	pub fn Leaves(&self) -> Vec<&Node> {
		self.Nodes
			.iter()
			.filter(|Each| self.Out(Each).is_empty())
			.collect()
	}

	/// The induced subgraph over `Keep`: the kept nodes and every connection
	/// whose both endpoints are kept, folded and validated.
	pub fn Subgraph(&self, Keep:&[Node]) -> Result<Self, Fold_Error> {
		let Nodes:Vec<Node> = self
			.Nodes
			.iter()
			.filter(|Each| Keep.iter().any(|One| One == *Each))
			.cloned()
			.collect();

		let Connections:Vec<Connection> = self
			.Connections
			.iter()
			.filter(|Each| Keep.contains(&Each.From) && Keep.contains(&Each.To))
			.cloned()
			.collect();

		Self::Fold(Nodes, Connections)
	}

	/// Check that every node and connection endpoint is valid and present.
	pub fn Validate(&self) -> Result<(), String> {
		for Each in &self.Nodes {
			Each.Check()?;
		}

		for Each in &self.Connections {
			Each.Check()?;

			if !self.Has(&Each.From) {
				return Err(format!(
					"connection from `{}` starts at a missing node",

					Each.From.Key()
				));
			}

			if !self.Has(&Each.To) {
				return Err(format!(
					"connection to `{}` ends at a missing node",

					Each.To.Key()
				));
			}
		}

		Ok(())
	}
}

/// One port on a cell.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Port {

	/// The port name.
	pub Name:String,

	/// The direction from the cell's point of view.
	pub Direction:Port_Direction,

	/// What the port carries.
	pub Kind:Port_Kind,
}

impl Port {

	/// Build a typed port.
	pub fn New(Name:&str, Direction:Port_Direction, Kind:Port_Kind) -> Self {
		Self { Name:Name.to_string(), Direction, Kind }
	}

	/// Check that the port is named and free of control characters.
	pub fn Check(&self) -> Result<(), String> {
		if self.Name.is_empty() {
			return Err(String::from("cell port has no name"));
		}

		if !::Report::Single_Line(&self.Name)

		{
			return Err(format!(
				"cell port `{}` contains a tab, newline or carriage return",

				self.Name
			));
		}

		Ok(())
	}

	/// The port's canonical line.
	pub fn Text(&self) -> String {
		format!(
			"port\t{}\t{}\t{}",

			self.Name,

			self.Direction.Name(),

			self.Kind.Name()
		)
	}

	/// Parse a port from its canonical line.
	pub fn Parse(Text:&str) -> Option<Self> {
		let Parts:Vec<&str> = Text.split('\t').collect();

		match Parts.as_slice() {
			["port", Name, Direction, Kind] => {
				let Out = Self::New(
					Name,

					Port_Direction::Parse(Direction)?,

					Port_Kind::Parse(Kind)?,
				);

				Out.Check().ok()?;

				Some(Out)
			},

			_ => None,
		}
	}
}

/// The direction of a cell port.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Port_Direction {

	In,

	Out,

	InOut,
}

impl Port_Direction {

	/// The direction's lowercase name.
	pub fn Name(self) -> &'static str {
		match self {
			Port_Direction::In => "in",

			Port_Direction::Out => "out",

			Port_Direction::InOut => "inout",
		}
	}

	/// Parse a direction from its lowercase name.
	pub fn Parse(Name:&str) -> Option<Self> {
		match Name {
			"in" => Some(Port_Direction::In),

			"out" => Some(Port_Direction::Out),

			"inout" => Some(Port_Direction::InOut),

			_ => None,
		}
	}

	/// Every direction.
	pub fn All() -> [Self; 3] {
		[Port_Direction::In, Port_Direction::Out, Port_Direction::InOut]
	}
}

/// What a cell port carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Port_Kind {

	Fact,

	Token,

	Env,

	Path,

	Attribute,

	Error,

	Telemetry,
}

impl Port_Kind {

	/// The kind's lowercase name.
	pub fn Name(self) -> &'static str {
		match self {
			Port_Kind::Fact => "fact",

			Port_Kind::Token => "token",

			Port_Kind::Env => "env",

			Port_Kind::Path => "path",

			Port_Kind::Attribute => "attribute",

			Port_Kind::Error => "error",

			Port_Kind::Telemetry => "telemetry",
		}
	}

	/// Parse a kind from its lowercase name.
	pub fn Parse(Name:&str) -> Option<Self> {
		match Name {
			"fact" => Some(Port_Kind::Fact),

			"token" => Some(Port_Kind::Token),

			"env" => Some(Port_Kind::Env),

			"path" => Some(Port_Kind::Path),

			"attribute" => Some(Port_Kind::Attribute),

			"error" => Some(Port_Kind::Error),

			"telemetry" => Some(Port_Kind::Telemetry),

			_ => None,
		}
	}

	/// Every kind.
	pub fn All() -> [Self; 7] {
		[
			Port_Kind::Fact,

			Port_Kind::Token,

			Port_Kind::Env,

			Port_Kind::Path,

			Port_Kind::Attribute,

			Port_Kind::Error,

			Port_Kind::Telemetry,
		]
	}
}

/// One attribute on a cell.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Attribute {

	/// The attribute name.
	pub Name:String,

	/// The attribute value.
	pub Value:String,
}

impl Attribute {

	/// Build one attribute.
	pub fn New(Name:&str, Value:&str) -> Self {
		Self { Name:Name.to_string(), Value:Value.to_string() }
	}

	/// Check that the attribute is named and free of control characters.
	pub fn Check(&self) -> Result<(), String> {
		if self.Name.is_empty() {
			return Err(String::from("cell attribute has no name"));
		}

		if !::Report::Single_Line(&self.Name)

			|| !::Report::Single_Line(&self.Value)

		{
			return Err(format!(
				"cell attribute `{}` contains a tab, newline or carriage \
				 return",
				self.Name
			));
		}

		Ok(())
	}

	/// The attribute's canonical line.
	pub fn Text(&self) -> String {
		format!("attr\t{}\t{}", self.Name, self.Value)
	}

	/// Parse an attribute from its canonical line.
	pub fn Parse(Text:&str) -> Option<Self> {
		let Parts:Vec<&str> = Text.split('\t').collect();

		match Parts.as_slice() {
			["attr", Name, Value] => {
				let Out = Self::New(Name, Value);

				Out.Check().ok()?;

				Some(Out)
			},

			_ => None,
		}
	}
}

/// The FPGA-like unit: identity, ports, attributes, body and emitted bitstream.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cell {

	/// Stable identity (usually an ARRT path or a manifest name).
	pub Id:String,

	/// Typed ports borrowed from the fabric.
	pub Ports:Vec<Port>,

	/// Declarative attributes (cfg feature, policy, tags, gate, error code).
	pub Attributes:Vec<Attribute>,

	/// The forward template/body.
	pub Body:String,

	/// The emitted tokens/text/paths/cargo lines.
	pub Bitstream:String,
}

impl Cell {

	/// Build an empty cell with only an identity.
	pub fn Empty(Id:&str) -> Self {
		Self {
			Id:Id.to_string(),

			Ports:Vec::new(),

			Attributes:Vec::new(),

			Body:String::new(),

			Bitstream:String::new(),
		}
	}

	/// Build one cell and canonicalize its ports and attributes.
	pub fn New(
		Id:String,

		mut Ports:Vec<Port>,

		mut Attributes:Vec<Attribute>,

		Body:String,

		Bitstream:String,
	) -> Self {
		Ports.sort();

		Attributes.sort();

		Self { Id, Ports, Attributes, Body, Bitstream }
	}

	/// The cell's port by name, if present.
	pub fn Port(&self, Name:&str) -> Option<&Port> {
		self.Ports.iter().find(|Each| Each.Name == Name)
	}

	/// Whether the cell declares a port with the given name.
	pub fn Has_Port(&self, Name:&str) -> bool { self.Port(Name).is_some() }

	/// Every port with the given direction, in canonical order.
	pub fn Ports_Of(&self, Direction:Port_Direction) -> Vec<&Port> {
		self.Ports.iter().filter(|Each| Each.Direction == Direction).collect()
	}

	/// The cell's attribute by name, if present.
	pub fn Attribute(&self, Name:&str) -> Option<&Attribute> {
		self.Attributes.iter().find(|Each| Each.Name == Name)
	}

	/// Whether the cell declares an attribute with the given name.
	pub fn Has_Attribute(&self, Name:&str) -> bool {
		self.Attribute(Name).is_some()
	}

	/// Check that the cell is named and its ports and attributes are unique.
	pub fn Check(&self) -> Result<(), String> {
		if self.Id.is_empty() {
			return Err(String::from("cell has no identity"));
		}

		let Invalid = |Value:&str| {
			!::Report::Single_Line(&Value)
		};

		if Invalid(&self.Id) {
			return Err(String::from(
				"cell identity contains a tab, newline or carriage return",
			));
		}

		if !::Report::Single_Line(&self.Body) || !::Report::Single_Line(&self.Bitstream) {
			return Err(format!(
				"cell `{}` body or bitstream contains a tab, newline or carriage return",

				self.Id
			));
		}

		let mut Ports = BTreeSet::new();

		for Port in &self.Ports {
			Port.Check()?;

			if !Ports.insert(Port.Name.as_str()) {
				return Err(format!(
					"cell `{}` repeats port `{}`",

					self.Id, Port.Name
				));
			}
		}

		let mut Attributes = BTreeSet::new();

		for Attribute in &self.Attributes {
			Attribute.Check()?;

			if !Attributes.insert(Attribute.Name.as_str()) {
				return Err(format!(
					"cell `{}` repeats attribute `{}`",

					self.Id, Attribute.Name
				));
			}
		}

		Ok(())
	}

	/// The cell's canonical description that the digest covers.
	pub fn Text(&self) -> String {
		let mut Text = format!("cell\t{}\n", self.Id);

		for Port in &self.Ports {
			Text.push_str(&format!(
				"port\t{}\t{}\t{}\n",

				Port.Name,

				Port.Direction.Name(),

				Port.Kind.Name()
			));
		}

		for Attribute in &self.Attributes {
			Text.push_str(&format!(
				"attr\t{}\t{}\n",

				Attribute.Name, Attribute.Value
			));
		}

		Text.push_str(&format!("body\t{}\n", self.Body));

		Text.push_str(&format!("bitstream\t{}\n", self.Bitstream));

		Text
	}

	/// Parse a cell from its canonical description.
	pub fn Parse(Text:&str) -> Option<Self> {
		let mut Lines = Text.lines();

		let Id = Lines.next()?.strip_prefix("cell\t")?.to_string();

		let mut Ports = Vec::new();

		let mut Attributes = Vec::new();

		let mut Body = None;

		let mut Bitstream = None;

		for Line in Lines {
			let Parts:Vec<&str> = Line.split('\t').collect();

			match Parts.as_slice() {
				["port", Name, Direction, Kind] => {
					Ports.push(Port::New(
						Name,

						Port_Direction::Parse(Direction)?,

						Port_Kind::Parse(Kind)?,
					));
				},

				["attr", Name, Value] => {
					Attributes.push(Attribute::New(Name, Value));
				},

				["body", Value] => Body = Some(Value.to_string()),

				["bitstream", Value] => Bitstream = Some(Value.to_string()),

				_ => return None,
			}
		}

		let Out = Self::New(Id, Ports, Attributes, Body?, Bitstream?);

		Out.Check().ok()?;

		Some(Out)
	}

	/// The cell's stable digest over its canonical description.
	pub fn Digest(&self) -> Digest { Digest_Of(&self.Text()) }

	/// The cell with ports and attributes in canonical order.
	pub fn Normalise(&self) -> Self {
		let mut Out = self.clone();

		Out.Ports.sort();

		Out.Attributes.sort();

		Out
	}
}

/// Canonical text for a sorted graph.
fn Canonical(Nodes:&[Node], Connections:&[Connection]) -> String {

	let mut Text = String::new();

	for Node in Nodes {
		Text.push_str("node\t");

		Text.push_str(&Node.Key());

		Text.push('\n');
	}

	for Connection in Connections {
		Text.push_str("edge\t");

		Text.push_str(&Connection.Key());

		Text.push('\n');
	}

	Text
}

/// SHA-256 of canonical text as lowercase hex.
pub fn Digest_Of(Text:&str) -> Digest { Materia::Seal::Digest_Of(Text) }

/// Find a cycle in the directed graph using a three-colour DFS.
fn Find_Cycle(Nodes:&[Node], Connections:&[Connection]) -> Option<Vec<String>> {

	let mut Adjacency:BTreeMap<String, Vec<String>> = BTreeMap::new();

	for Node in Nodes {
		Adjacency.entry(Node.Key()).or_default();
	}

	for Connection in Connections {
		Adjacency
			.entry(Connection.From.Key())
			.or_default()
			.push(Connection.To.Key());
	}

	let mut Colour:BTreeMap<String, u8> = BTreeMap::new();

	let mut Path = Vec::new();

	for Node in Adjacency.keys() {
		if Colour.get(Node).copied().unwrap_or(0) == 0 {
			if let Some(Cycle) = Visit(Node, &Adjacency, &mut Colour, &mut Path)

			{
				return Some(Cycle);
			}
		}
	}

	None
}

fn Visit(
	Node:&str,

	Adjacency:&BTreeMap<String, Vec<String>>,

	Colour:&mut BTreeMap<String, u8>,

	Path:&mut Vec<String>,
) -> Option<Vec<String>> {

	Colour.insert(Node.to_string(), 1);

	Path.push(Node.to_string());

	if let Some(Next) = Adjacency.get(Node) {
		for Target in Next {
			match Colour.get(Target).copied().unwrap_or(0) {
				1 => {
					let Start = Path
						.iter()
						.position(|Each| Each == Target)
						.unwrap_or(0);

					let mut Cycle = Path[Start..].to_vec();

					Cycle.push(Target.clone());

					return Some(Cycle);
				},

				0 => {
					if let Some(Cycle) = Visit(Target, Adjacency, Colour, Path)

					{
						return Some(Cycle);
					}
				},

				_ => {},
			}
		}
	}

	Path.pop();

	Colour.insert(Node.to_string(), 2);

	None
}

/// A set of nodes, used by censuses and gates.
pub fn Unique_Nodes(Nodes:&[Node]) -> BTreeSet<String> {

	Nodes.iter().map(Node::Key).collect()
}

/// Declare one Element's Materia assembly: its materials, requires/provides
/// keys, and the folded Backplane graph. One macro keeps every Element's
/// assembly file to its declaration instead of a copy of the same functions.
#[macro_export]
macro_rules! Element_Assembly {
	(
		Name: $Name:literal,
		Materials: [ $( ( $Material:literal, $Division:ident, $Operation:literal, $Input:literal, $Output:literal ) ),* $(,)? ],
		Requires: [ $($Require:literal),* $(,)? ],
		Provides: [ $($Provide:literal),* $(,)? ] $(,)?
	) => {
		/// The materials this Element implements.
		pub fn Materials() -> Vec<::Materia::Material> {
			vec![
				$( ::Materia::Material::New(
					$Material,
					::Materia::Catalogue::Division::$Division,
					$Operation,
					$Input,
					$Output,
				) ),*
			]
		}

		/// The Division/Operation address of each material.
		pub fn Addresses() -> Vec<String> {
			::Materia::Addresses(&Materials())
		}

		/// One qualified provider per material: the Element's own implementation
		/// of each Division/Operation it declares.
		pub fn Providers() -> Vec<::Materia::Provider> {
			let Element = $Name;

			Materials()
				.into_iter()
				.filter_map(|Each| {
					let Address = Each.Address()?;

					Some(::Materia::Provider::New(
						&format!("{Element}.{}", Each.Name),
						&Address,
						&format!("{Element}::{}", Each.Name),
						::Materia::Qualification::New(
							&Address,
							&format!(
								"receipt:{Element}/{}#Provider_Check",
								Each.Name
							),
						),
					))
				})
				.collect()
		}

		/// One closure record per material (pure material closure; provider
		/// dependency closure is filled when providers are extracted).
		pub fn Closures() -> Vec<::Materia::Closure> {
			Materials()
				.into_iter()
				.map(|Each| ::Materia::Closure::New(&Each.Name))
				.collect()
		}

		/// The Element's assembly over its materials.
		pub fn Declaration() -> ::Materia::Assembly {
			::Materia::Assembly::From_Materials(
				$Name,
				&Materials(),
				&[$($Require),*],
				&[$($Provide),*],
			)
		}

		/// Fold the assembly into a Backplane graph and validate it.
		pub fn Graph() -> Result<$crate::Backplane, String> {
			let Declaration = Declaration();

			let Materials = Materials();

			::Materia::Check_Materials(&Materials)?;

			::Materia::Check_Providers(&Materials, &Providers())?;

			::Materia::Closures_Independent(&Closures())?;

			let Provider_Pairs:Vec<(String, String)> = Providers()
				.into_iter()
				.zip(Materials.iter().cloned())
				.map(|(Each, Material)| (Each.Name, Material.Name))
				.collect();

			let Out = $crate::Assembly_Graph(
				&Declaration.Name,
				&Declaration.Materials,
				&Declaration.Requires,
				&Declaration.Provides,
				&Provider_Pairs,
			)
			.map_err(|Why| Why.Text())?;

			Out.Validate()?;

			Ok(Out)
		}
	};
}

/// Expand the shared assembly integration test for one Element crate.
#[macro_export]
macro_rules! Element_Assembly_Test {
	($Crate:ident, $Name:literal) => {
		#[test]
		fn Assembly_Graph_Validates() {
			let Graph = $Crate::Assembly::Graph()
				.expect("the Element graph folds and validates");

			assert!(!Graph.Nodes.is_empty());

			assert!(Graph.Validate().is_ok());

			assert!(!$Crate::Assembly::Materials().is_empty());

			assert!(!$Crate::Assembly::Addresses().is_empty());

			::Materia::Check_Materials(&$Crate::Assembly::Materials())
				.expect("every material passes Check");

			assert_eq!(
				$Crate::Assembly::Addresses().len(),
				$Crate::Assembly::Materials().len(),
				"every material resolves an address"
			);

			assert_eq!(
				$Crate::Assembly::Providers().len(),
				$Crate::Assembly::Materials().len(),
				"every material has a qualified provider"
			);

			::Materia::Check_Providers(
				&$Crate::Assembly::Materials(),
				&$Crate::Assembly::Providers(),
			)
			.expect("every material has a qualified provider");

			assert!(
				::Materia::Providers_Qualified(&$Crate::Assembly::Providers())
					.is_ok(),
				"every provider is uniquely named and qualified"
			);

			assert_eq!(
				$Crate::Assembly::Closures().len(),
				$Crate::Assembly::Materials().len(),
				"every material has a closure record"
			);

			assert!(
				::Materia::Closures_Independent(&$Crate::Assembly::Closures())
					.is_ok(),
				"every material closure is independent"
			);

			$Crate::Assembly::Declaration()
				.Check()
				.expect("the Element declaration passes Check");

			let Declaration = $Crate::Assembly::Declaration();

			let Root = ::Backplane::Node::Assembly($Name.to_string());

			let Closed = Graph.Closure(&Root);

			for Each in &Declaration.Materials {
				assert!(
					Closed
						.iter()
						.any(|One| One == &::Backplane::Node::Material(Each.clone())),
					"material `{Each}` is in the closure"
				);
			}

			for Each in &Declaration.Provides {
				assert!(
					Closed
						.iter()
						.any(|One| One == &::Backplane::Node::Provider(Each.clone())),
					"provider `{Each}` is in the closure"
				);
			}

			for Each in &$Crate::Assembly::Providers() {
				assert!(
					Closed.iter().any(|One| {
						One == &::Backplane::Node::Provider(Each.Name.clone())
					}),
					"material provider `{}` is in the closure",
					Each.Name
				);
			}
		}
	};
}
