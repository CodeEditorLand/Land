//! # Connective: the FPGA-like connective substrate
//!
//! ## What this is
//!
//! The typed graph shared by Factory, Store, Composite assemblies and the build
//! shim: `Node` is a material, provider, operation, assembly, cell, rail,
//! report, evidence, machine, cue, guard, activation, invocation, receipt,
//! parameter, binding, check, capability, composition, route or manifest;
//! `Connection` is a typed edge between two nodes; `Connective` is the folded,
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

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

pub mod Build;

pub mod Environment;

pub mod Regime;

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

		if !::Evidential::Single_Line(&Name) {
			return Err(format!(
				"backplane node of kind `{}` contains a tab, newline or \
				 carriage return",
				self.Kind()
			));
		}

		Ok(())
	}
}

// The node kind, one lowercase word, and `From`: the kind plus its payload.
// `Parse` below keeps the `kind:name` split and the empty-name refusal and
// hands the two halves to `From`.
crate::Keyed! {
	Enum: Node,

	Get: Kind,

	Param: Kind,

	Payload: Name,

	Rows: {
		Material(Name.to_string()) => "material",

		Provider(Name.to_string()) => "provider",

		Operation(Name.to_string()) => "operation",

		Assembly(Name.to_string()) => "assembly",

		Cell(Name.to_string()) => "cell",

		Rail(Name.to_string()) => "rail",

		Report(Name.to_string()) => "report",

		Evidence(Name.to_string()) => "evidence",

		Machine(Name.to_string()) => "machine",

		Cue(Name.to_string()) => "cue",

		Guard(Name.to_string()) => "guard",

		Activation(Name.to_string()) => "activation",

		Invocation(Name.to_string()) => "invocation",

		Receipt(Name.to_string()) => "receipt",

		Parameter(Name.to_string()) => "parameter",

		Binding(Name.to_string()) => "binding",

		Check(Name.to_string()) => "check",

		Capability(Name.to_string()) => "capability",

		Composition(Name.to_string()) => "composition",

		Route(Name.to_string()) => "route",

		Manifest(Name.to_string()) => "manifest",

		Error(Name.to_string()) => "error",

		Telemetry(Name.to_string()) => "telemetry",
	},
}

impl Node {
	/// Parse a node from `kind:name`, the same form `Key` emits.
	pub fn Parse(Text:&str) -> Option<Self> {
		let (Kind, Name) = Text.split_once(':')?;

		if Name.is_empty() {
			return None;
		}

		Self::From_Kind(Kind, Name)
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

// The edge's spelling in the canonical graph, and its parse from the
// lowercase name.
crate::Keyed! {
	Enum: Edge,

	Get: Name,

	Param: Name,

	Rows: {
		Requires => "requires",

		Provides => "provides",

		Binds => "binds",

		Activates => "activates",

		Guards => "guards",

		Protects => "protects",

		Uses => "uses",

		Subscribes => "subscribes",

		Emits => "emits",

		Derives => "derives",

		Evidences => "evidences",

		Owns => "owns",

		Borrows => "borrows",

		Selects => "selects",

		Includes => "includes",

		Excludes => "excludes",

		Reconciles => "reconciles",
	},
}

impl Edge {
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

			Fold_Error::Malformed(Line) => {
				format!("malformed graph line: {Line}")
			},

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
) -> Result<Connective, Fold_Error> {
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

	Connective::Fold(Nodes, Connections)
}

/// The folded graph: unique sorted nodes, unique sorted connections and one
/// stable digest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Connective {
	/// Every node, sorted by canonical key.
	pub Nodes:Vec<Node>,

	/// Every connection, sorted by canonical key.
	pub Connections:Vec<Connection>,

	/// The digest of the canonical graph text.
	pub Digest:Digest,
}

impl Connective {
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
					Edge::Requires
						| Edge::Uses
						| Edge::Includes
						| Edge::Provides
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
		self.Nodes.iter().filter(|Each| self.In(Each).is_empty()).collect()
	}

	/// Nodes with no outgoing connection.
	pub fn Leaves(&self) -> Vec<&Node> {
		self.Nodes.iter().filter(|Each| self.Out(Each).is_empty()).collect()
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

		if !::Evidential::Single_Line(&self.Name) {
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

// The direction's lowercase name, and its parse from that name.
crate::Keyed! {
	Enum: Port_Direction,

	Get: Name,

	Param: Name,

	Rows: {
		In => "in",

		Out => "out",

		InOut => "inout",
	},
}

impl Port_Direction {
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

// The kind's lowercase name, and its parse from that name.
crate::Keyed! {
	Enum: Port_Kind,

	Get: Name,

	Param: Name,

	Rows: {
		Fact => "fact",

		Token => "token",

		Env => "env",

		Path => "path",

		Attribute => "attribute",

		Error => "error",

		Telemetry => "telemetry",
	},
}

impl Port_Kind {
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

		if !::Evidential::Single_Line(&self.Name)
			|| !::Evidential::Single_Line(&self.Value)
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

		let Invalid = |Value:&str| !::Evidential::Single_Line(&Value);

		if Invalid(&self.Id) {
			return Err(String::from(
				"cell identity contains a tab, newline or carriage return",
			));
		}

		if !::Evidential::Single_Line(&self.Body)
			|| !::Evidential::Single_Line(&self.Bitstream)
		{
			return Err(format!(
				"cell `{}` body or bitstream contains a tab, newline or \
				 carriage return",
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
pub fn Digest_Of(Text:&str) -> Digest { Composite::Seal::Digest_Of(Text) }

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

/// One row per variant derives a vocabulary enum's key getter and its parse.
///
/// Unit table (`Edge`, `Port_Direction`, `Port_Kind`, `Machine`, `State`,
/// `Reason`): `Keyed! { Enum: Edge, Get: Name, Param: Name, Rows: { Requires
/// => "requires", ... } }` emits `Name(&self) -> &'static str` and
/// `Parse(Name:&str) -> Option<Self>`.
///
/// Payload table (`Node`): `Keyed! { Enum: Node, Get: Kind, Param: Kind,
/// Payload: Name, Rows: { Material(Name.to_string()) => "material", ... } }`
/// emits `Kind(&self) -> &'static str` and `From_Kind(Kind:&str, Name:&str) ->
/// Option<Self>`; the caller keeps its own `Parse` for the `kind:name` split.
///
/// `Param:` is a header because macro_rules hygiene keeps a transcriber-local
/// parameter from seeing the call-site constructor tokens in the rows.
/// `All()` stays hand-written on each enum: it lists variants, not literals.
/// This is the enum-getter shape (it emits `impl` fns), distinct from the
/// `Trigger!` match tables.
#[macro_export]
macro_rules! Keyed {

	(
		Enum: $Enum:ident,

		Get: $Get:ident,

		Param: $Param:ident,

		Payload: $Payload:ident,

		Rows: { $($Rows:tt)* } $(,)?
	) => {
		$crate::Keyed!(@Payload $Enum $Get $Param $Payload [] []; $($Rows)*);
	};

	(
		Enum: $Enum:ident,

		Get: $Get:ident,

		Param: $Param:ident,

		Rows: { $($Rows:tt)* } $(,)?
	) => {
		$crate::Keyed!(@Unit $Enum $Get $Param [] []; $($Rows)*);
	};

	// Payload row: `Variant(Ctor tokens) => "literal",`
	(
		@Payload $Enum:ident $Get:ident $Param:ident $Payload:ident
		[$($G:tt)*] [$($P:tt)*];
		$V:ident ( $($Ctor:tt)* ) => $s:literal, $($rest:tt)*
	) => {
		$crate::Keyed!(@Payload $Enum $Get $Param $Payload
			[$($G)* Self::$V(..) => $s,]
			[$($P)* $s => Some(Self::$V($($Ctor)*)),];
			$($rest)*);
	};

	// Payload row without a payload: `Variant => "literal",`
	(
		@Payload $Enum:ident $Get:ident $Param:ident $Payload:ident
		[$($G:tt)*] [$($P:tt)*];
		$V:ident => $s:literal, $($rest:tt)*
	) => {
		$crate::Keyed!(@Payload $Enum $Get $Param $Payload
			[$($G)* Self::$V => $s,]
			[$($P)* $s => Some(Self::$V),];
			$($rest)*);
	};

	// Payload table complete: the getter and `From_Kind`.
	(
		@Payload $Enum:ident $Get:ident $Param:ident $Payload:ident
		[$($G:tt)*] [$($P:tt)*];
	) => {
		impl $Enum {
			/// The variant's declared literal.
			pub fn $Get(&self) -> &'static str {
				match self {
					$($G)*
				}
			}

			/// Build the variant from its kind literal and payload.
			pub fn From_Kind($Param:&str, $Payload:&str) -> Option<Self> {
				match $Param {
					$($P)*
					_ => None,
				}
			}
		}
	};

	// Unit row: `Variant => "literal",`
	(
		@Unit $Enum:ident $Get:ident $Param:ident [$($G:tt)*] [$($P:tt)*];
		$V:ident => $s:literal, $($rest:tt)*
	) => {
		$crate::Keyed!(@Unit $Enum $Get $Param
			[$($G)* Self::$V => $s,]
			[$($P)* $s => Some(Self::$V),];
			$($rest)*);
	};

	// Unit table complete: the getter and `Parse`.
	(
		@Unit $Enum:ident $Get:ident $Param:ident [$($G:tt)*] [$($P:tt)*];
	) => {
		impl $Enum {
			/// The variant's declared literal.
			pub fn $Get(&self) -> &'static str {
				match self {
					$($G)*
				}
			}

			/// Parse the variant from its declared literal.
			pub fn Parse($Param:&str) -> Option<Self> {
				match $Param {
					$($P)*
					_ => None,
				}
			}
		}
	};
}

/// The Lookup spelling of the single `Trigger!` match table.
///
/// `Lookup! { Match: Key, Rows: { "a" => "value", "b" | "c" => "other" },
/// Fallback: "default" }` emits `match Key { "a" => "value", "b" | "c" =>
/// "other", _ => "default" }`. It delegates to `Trigger!`, which accepts
/// or-patterns (`$Pat:pat` accepts top-level or-patterns in edition 2021),
/// optional outer attributes (`#[cfg(...)]` on a gated row, emitted verbatim
/// on the arm), optional `if` guards, and keeps row order as written.
#[macro_export]
macro_rules! Lookup {

	($($t:tt)*) => {
		$crate::Trigger!($($t)*)
	};
}

/// One row per key derives a guarded dispatch match.
///
/// `Trigger! { Match: Key, Rows: { "a" => "value", "b" if Ready => "other" },
/// Fallback: "default" }` emits `match Key { "a" => "value", "b" if Ready =>
/// "other", _ => "default" }`. The optional `Log: $Log:ident, Channel:
/// $Channel:literal` headers emit `{ let Key = $Key; match Key { "a" =>
/// { $Log!($Channel, "{}", Key); value }, ... _ => "default" } }`, logging
/// every hit on one channel without re-evaluating the scrutinee. Rows carry
/// outer attributes, or-patterns and optional `if` guards, and row order is
/// kept as written. `Lookup!` and `Routes!` are the Lookup and Routes
/// spellings of this one table.
#[macro_export]
macro_rules! Trigger {

	(
		Match: $Key:expr,

		Log: $Log:ident,

		Channel: $Channel:literal,

		Rows: {
			$( $(#[$Attr:meta])* $Pat:pat $(if $Guard:expr)? => $Rhs:expr ),* $(,)?
		},

		Fallback: $Fallback:expr $(,)?
	) => {{
		let Key = $Key;

		match Key {
			$($(#[$Attr])* $Pat $(if $Guard)? => { $Log!($Channel, "{}", Key); $Rhs },)*
			_ => $Fallback,
		}
	}};

	(
		Match: $Key:expr,

		Rows: {
			$( $(#[$Attr:meta])* $Pat:pat $(if $Guard:expr)? => $Rhs:expr ),* $(,)?
		},

		Fallback: $Fallback:expr $(,)?
	) => {
		match $Key {
			$($(#[$Attr])* $Pat $(if $Guard)? => $Rhs,)*
			_ => $Fallback,
		}
	};
}

/// One miss arm unwraps a `Result` or `Option` or yields the miss value.
///
/// `Recover! { Result: Expr, Miss: |Why| fallback }` binds the error to `Why`
/// and evaluates `fallback`; `Recover! { Result: Expr, Miss: fallback }` and
/// `Recover! { Option: Expr, Miss: fallback }` discard the miss. The miss
/// expression is only evaluated on the miss arm, so `return None` or a panic
/// stays lazy. A compile-error unwrap has no shape of its own:
/// `Recover! { Result: Expr, Miss: |Why| return Why.to_compile_error().into()
/// }` is the whole of `match Expr { Ok(Each) => Each, Err(Why) => return ...
/// }`.
#[macro_export]
macro_rules! Recover {
	(Result: $Expr:expr,Miss: | $Why:ident | $Miss:expr $(,)?) => {
		match $Expr {
			Ok(Each) => Each,

			Err($Why) => $Miss,
		}
	};

	(Result: $Expr:expr,Miss: $Miss:expr $(,)?) => {
		match $Expr {
			Ok(Each) => Each,

			Err(_) => $Miss,
		}
	};

	(Option: $Expr:expr,Miss: $Miss:expr $(,)?) => {
		match $Expr {
			Some(Each) => Each,

			None => $Miss,
		}
	};
}

/// A sequence of fallible operand steps that share one miss arm.
///
/// `Ladder! { Miss: return None, Steps: { a = Result: expr, b = Option:
/// expr }, Then: { body } }` emits `let a = Recover!(Result: expr, Miss:
/// return None); let b = ...; body`. Each step unwraps into its binding and
/// the whole ladder yields the `Then` block's value; any step's miss runs the
/// single `Miss` expression.
#[macro_export]
macro_rules! Ladder {

	(
		Miss: $Miss:expr,

		Steps: { $( $Var:ident = $Kind:ident: $Expr:expr ),* $(,)? },

		Then: $Then:block $(,)?
	) => {{
		$( let $Var = $crate::Recover!($Kind: $Expr, Miss: $Miss); )*
		$Then
	}};
}

/// The Routes spelling of the single `Trigger!` match table.
///
/// `Routes! { Match: Key, Log: dev_log, Channel: "git", Rows: { "a" =>
/// result_a, "b" => result_b }, Fallback: None }` emits `{ let Key = $Key;
/// match Key { "a" => { dev_log!("git", "{}", Key); result_a }, "b" => { ... },
/// _ => None } }`. Without `Log`/`Channel` it emits the plain lookup match.
/// It delegates to `Trigger!`, so rows carry attributes, or-patterns and
/// guards, row order is kept as written, and the fallback arm catches every
/// miss.
#[macro_export]
macro_rules! Routes {

	($($t:tt)*) => {
		$crate::Trigger!($($t)*)
	};
}

/// One row per variant derives a variant -> literal getter.
///
/// `Names! { Enum: Word, Get: Name, Rows: { Kind => "kind", Repository =>
/// "repo" } }` emits `impl Word { pub fn Name(&self) -> &'static str { match
/// self { Self::Kind { .. } => "kind", Self::Repository { .. } => "repo" } }
/// }`. The literal is explicit in the row, so exceptions and case transforms
/// stay rows; `Self::$V { .. }` matches unit and payload variants alike, and
/// row order is kept as written. This is the enum-getter shape (it emits an
/// `impl` fn), distinct from the `Trigger!` match tables.
#[macro_export]
macro_rules! Names {

	(
		Enum: $Enum:ident,

		Get: $Get:ident,

		Rows: { $($V:ident => $s:literal),* $(,)? } $(,)?
	) => {
		impl $Enum {
			/// The variant's declared literal.
			pub fn $Get(&self) -> &'static str {
				match self {
					$(Self::$V { .. } => $s,)*
				}
			}
		}
	};
}

/// One logging macro call on a named channel.
///
/// `Logged!(dev_log, "air", "{}", msg)` emits `dev_log!("air", "{}", msg)`;
/// extra arguments repeat the format tail verbatim. The log macro is a header
/// (`$Log:ident`), so the shared lexicon never names an Element-local macro,
/// and the format plus its arguments stay at the call site where the
/// placeholder count is checked.
#[macro_export]
macro_rules! Logged {

	(
		$Log:ident,

		$Channel:literal,

		$Format:literal $(, $Arg:expr)* $(,)?
	) => {
		$Log!($Channel, $Format $(, $Arg)*)
	};
}

/// One `panic!` call with a format and its arguments.
///
/// `Panicked!("expected a rewrite, got {:?}", Other)` emits
/// `panic!("expected a rewrite, got {:?}", Other)`. A macro invocation has no
/// value to pipe, so the shape is a macro beside the expression templates.
#[macro_export]
macro_rules! Panicked {

	($Format:literal $(, $Arg:expr)* $(,)?) => {
		panic!($Format $(, $Arg)*)
	};
}

/// Print one argument-free line to stderr and exit with the code.
///
/// `Fatal!("store: {Why}", 1)` emits `{ eprintln!("store: {Why}");
/// std::process::exit(1); }`. Two statements cannot be an expression
/// template, so the shape is a block; the format carries its own inline
/// captures (`{Why}`) because the line is printed without arguments.
#[macro_export]
macro_rules! Fatal {
	($Format:literal, $Code:expr $(,)?) => {{
		eprintln!($Format);

		std::process::exit($Code);
	}};
}

/// A gRPC internal refusal from one format and its arguments.
///
/// `Internal!(Status, "workspace symbols failed: {}", Error)` emits
/// `Err(Status::internal(format!("workspace symbols failed: {}", Error)))`.
/// The status type is a header (`$Status:ident`), so the shared lexicon never
/// names an Element-local RPC type.
#[macro_export]
macro_rules! Internal {

	($Status:ident, $Format:literal $(, $Arg:expr)* $(,)?) => {
		Err($Status::internal(format!($Format $(, $Arg)*)))
	};
}

/// Refuse the enclosing function with one formatted message.
///
/// `Refused!("invalid circuit breaker config: {}", e)` emits
/// `{ return Err(format!("invalid circuit breaker config: {}", e)); }`. The
/// `return` lives in the block, so the shape is a statement rather than a
/// pipe stage.
#[macro_export]
macro_rules! Refused {

	($Format:literal $(, $Arg:expr)* $(,)?) => {{
		return Err(format!($Format $(, $Arg)*));
	}};
}

/// Declare one Element's Composite assembly: its materials, requires/provides
/// keys, and the folded Connective graph. One macro keeps every Element's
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
		pub fn Materials() -> Vec<::Composite::Material> {
			$(
				const _: () = assert!(
					::Composite::Catalogue::Division::$Division.Valid_Operation($Operation),

					"material Operation is outside its Division"
				);
			)*

			vec![
				$( ::Composite::Material::New(
					$Material,

					::Composite::Catalogue::Division::$Division,

					$Operation,

					$Input,

					$Output,
				) ),*
			]
		}

		/// The Division/Operation address of each material.
		pub fn Addresses() -> Vec<String> {
			::Composite::Addresses(&Materials())
		}

		/// One qualified provider per material: the Element's own implementation
		/// of each Division/Operation it declares.
		pub fn Providers() -> Vec<::Composite::Provider> {
			let Element = $Name;

			Materials()
				.into_iter()
				.filter_map(|Each| {
					let Address = Each.Address()?;

					let Evidence = format!("material:{}", Each.Digest());

					Some(::Composite::Provider::New(
						&format!("{Element}.{}", Each.Name),

						&Address,

						&format!("{Element}::{}", Each.Name),

						::Composite::Qualification::New(&Address, &Evidence),
					))
				})
				.collect()
		}

		/// The Element's assembly over its materials.
		pub fn Declaration() -> ::Composite::Assembly {
			::Composite::Assembly::From_Materials(
				$Name,

				&Materials(),

				&[$($Require),*],

				&[$($Provide),*],
			)
		}

		/// Fold the assembly into a Connective graph and validate it.
		pub fn Graph() -> Result<$crate::Connective, String> {
			let Declaration = Declaration();

			let Materials = Materials();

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

			$Crate::Assembly::Declaration()
				.Check()
				.expect("the Element declaration passes Check");

			let Declaration = $Crate::Assembly::Declaration();

			let Root = ::Connective::Node::Assembly($Name.to_string());

			let Closed = Graph.Closure(&Root);

			for Each in &Declaration.Materials {
				assert!(
					Closed.iter().any(|One| {
						One == &::Connective::Node::Material(Each.clone())
					}),
					"material `{Each}` is in the closure"
				);
			}

			for Each in &Declaration.Provides {
				assert!(
					Closed.iter().any(|One| {
						One == &::Connective::Node::Provider(Each.clone())
					}),
					"provider `{Each}` is in the closure"
				);
			}

			for Each in &$Crate::Assembly::Providers() {
				assert!(
					Closed.iter().any(|One| {
						One == &::Connective::Node::Provider(Each.Name.clone())
					}),
					"material provider `{}` is in the closure",
					Each.Name
				);
			}
		}
	};
}
