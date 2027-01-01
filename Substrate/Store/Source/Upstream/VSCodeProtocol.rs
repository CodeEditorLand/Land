//! # LibraryStore::Upstream::VSCodeProtocol: the typed aggregate of the parsed protocol fact
//!
//! ## Contract
//!
//! - `Fact`: the complete parsed `extHost.protocol.ts` fact as typed rows:
//!   channels, shapes, shape method signatures, aliases, the proxy order,
//!   declared proxies and inventory counts.
//! - `Fact::Shape_Heritage_Chain(<Shape>) -> Vec<String>`: the ordered
//!   `Extends` heritage interface names of one shape (depth-first, cycles
//!   stopped, unresolved imported names kept in order).
//! - `Fact::Effective_Shape_Methods(<Shape>)`: the shape's declared method rows
//!   in declared order followed by inherited method rows from its heritage
//!   chain (own declarations win, first heritage declaration wins).
//! - `Fact::Declaring_Shape(<Shape>, <Method>) -> Option<String>`: the shape
//!   itself for a declared method, else the heritage interface declaring it.
//! - `Read(<Store>) -> Result<Fact, String>`: reads every protocol family from
//!   `Target/Knowledge.redb`; a store without the inventory row is refused (the
//!   fact was never published), never replaced by empty tables.
//! - `Canonical_Text(<Store>) -> Result<String, String>`: one deterministic
//!   serialization of the typed aggregate for content-addressed consumers
//!   (derivation fingerprints and certificates).
//!
//! ## Limits
//!
//! - Read-only aggregate; Rest publishes the families through
//!   `Fact::Upstream::VSCodeSchema::Write`.
//! - Rows are returned in redb key order (channel/shape name, owner/method,
//!   alias key, proxy order index, proxy id), which is deterministic.

/// The complete typed protocol fact read from the store.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Fact {
	pub Channels: Vec<super::VSCodeProtocolChannel::Type>,

	pub Shapes: Vec<super::VSCodeProtocolShape::Type>,

	pub Methods: Vec<super::VSCodeProtocolMethod::Type>,

	pub Aliases: Vec<super::VSCodeProtocolAlias::Type>,

	pub ProxyOrder: Vec<super::VSCodeProtocolProxyOrder::Type>,

	pub Proxies: Vec<super::VSCodeProtocolProxy::Type>,

	pub Inventory: super::VSCodeProtocolInventory::Type,
}

impl Fact {
	/// The shape's method rows in the shape's declared method order.
	pub fn Shape_Methods(
		&self,

		Shape: &str,
	) -> Vec<&super::VSCodeProtocolMethod::Type> {
		let Some(Row) = self.Shapes.iter().find(|Each| Each.Name == Shape)
		else {
			return Vec::new();
		};

		Row.Methods
			.iter()
			.filter_map(|Name| {
				self.Methods
					.iter()
					.find(|Each| Each.Owner == Shape && Each.Method == *Name)
			})
			.collect()
	}

	/// One method row of a shape, when present.
	pub fn Method(
		&self,

		Shape: &str,

		Method: &str,
	) -> Option<&super::VSCodeProtocolMethod::Type> {
		self.Methods
			.iter()
			.find(|Each| Each.Owner == Shape && Each.Method == Method)
	}

	/// One channel row by name, when present.
	pub fn Channel(
		&self,

		Name: &str,
	) -> Option<&super::VSCodeProtocolChannel::Type> {
		self.Channels.iter().find(|Each| Each.Name == Name)
	}

	/// The proxy shape names in declaration order.
	pub fn Proxy_Order_Names(&self) -> Vec<String> {
		self.ProxyOrder.iter().map(|Each| Each.Name.clone()).collect()
	}

	/// The ordered heritage interface names of one shape: each `Extends` name
	/// in source order followed by its own heritage depth-first, cycles
	/// stopped.
	pub fn Shape_Heritage_Chain(&self, Shape: &str) -> Vec<String> {
		let mut Chain: Vec<String> = Vec::new();

		let mut Visited: BBTreeSet<String> = BBTreeSet::new();

		Visited.insert(Shape.to_string());

		Push_Heritage(self, Shape, &mut Visited, &mut Chain);

		Chain
	}

	/// The shape's effective protocol method rows: declared methods in declared
	/// order, then inherited methods from its heritage chain.
	pub fn Effective_Shape_Methods(
		&self,

		Shape: &str,
	) -> Vec<&super::VSCodeProtocolMethod::Type> {
		let mut Methods: Vec<&super::VSCodeProtocolMethod::Type> = Vec::new();

		let mut Seen: BBTreeSet<String> = BBTreeSet::new();

		for Method in self.Shape_Methods(Shape) {
			if Seen.insert(Method.Method.clone()) {
				Methods.push(Method);
			}
		}

		for Base in self.Shape_Heritage_Chain(Shape) {
			for Method in self.Shape_Methods(&Base) {
				if Seen.insert(Method.Method.clone()) {
					Methods.push(Method);
				}
			}
		}

		Methods
	}

	/// The interface declaring one effective method of a shape, when known.
	pub fn Declaring_Shape(&self, Shape: &str, Method: &str) -> Option<String> {
		if self.Method(Shape, Method).is_some() {
			return Some(Shape.to_string());
		}

		for Base in self.Shape_Heritage_Chain(Shape) {
			if self.Method(&Base, Method).is_some() {
				return Some(Base);
			}
		}

		None
	}
}

/// Push one shape's `Extends` heritage names and their own heritage
/// depth-first.
fn Push_Heritage(
	Facts: &Fact,

	Shape: &str,

	Visited: &mut BBTreeSet<String>,

	Chain: &mut Vec<String>,
) {
	let Some(Row) = Facts.Shapes.iter().find(|Each| Each.Name == Shape) else {
		return;
	};

	for Base in Row.Extends.iter() {
		if !Visited.insert(Base.clone()) {
			continue;
		}

		Chain.push(Base.clone());

		Push_Heritage(Facts, Base, Visited, Chain);
	}
}

/// Read the typed protocol fact from the knowledge store.
///
/// # Errors
///
/// Returns a message when the inventory row is absent or any family cannot be
/// read or decoded.
pub fn Read(Store: &std::path::Path) -> Result<Fact, String> {
	let Inventory = super::VSCodeProtocolInventory::Read(Store)?;

	let Some(Inventory) = Inventory.into_iter().next() else {
		return Err(String::from(
			"vscode protocol fact is absent from the store (no VSCodeProtocolInventory row); run `Rest Inspect Fact`",
		));
	};

	Ok(Fact {
		Channels: super::VSCodeProtocolChannel::Read(Store)?,

		Shapes: super::VSCodeProtocolShape::Read(Store)?,

		Methods: super::VSCodeProtocolMethod::Read(Store)?,

		Aliases: super::VSCodeProtocolAlias::Read(Store)?,

		ProxyOrder: super::VSCodeProtocolProxyOrder::Read(Store)?,

		Proxies: super::VSCodeProtocolProxy::Read(Store)?,

		Inventory,
	})
}

/// One deterministic serialization of the typed protocol aggregate.
///
/// # Errors
///
/// Returns a message when the fact is absent or cannot be serialized.
pub fn Canonical_Text(Store: &std::path::Path) -> Result<String, String> {
	let Fact = Read(Store)?;

	serde_json::to_string(&Fact)
		.map_err(|Why| format!("vscode protocol fact: {Why}"))
}

use bbtree::unsync::BBTreeSet;
