//! # LibraryStore::Upstream::VSCodeProtocol: the typed aggregate of the parsed protocol fact
//!
//! ## Contract
//!
//! - `Fact`: the complete parsed `extHost.protocol.ts` fact as typed rows:
//!   channels, shapes, shape method signatures, aliases, the proxy order,
//!   declared proxies and inventory counts.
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

	pub Channels:Vec<super::VSCodeProtocolChannel::Type>,

	pub Shapes:Vec<super::VSCodeProtocolShape::Type>,

	pub Methods:Vec<super::VSCodeProtocolMethod::Type>,

	pub Aliases:Vec<super::VSCodeProtocolAlias::Type>,

	pub ProxyOrder:Vec<super::VSCodeProtocolProxyOrder::Type>,

	pub Proxies:Vec<super::VSCodeProtocolProxy::Type>,

	pub Inventory:super::VSCodeProtocolInventory::Type,
}

impl Fact {

	/// The shape's method rows in the shape's declared method order.
	pub fn Shape_Methods(
		&self,

		Shape:&str,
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

		Shape:&str,

		Method:&str,
	) -> Option<&super::VSCodeProtocolMethod::Type> {
		self.Methods
			.iter()
			.find(|Each| Each.Owner == Shape && Each.Method == Method)
	}

	/// One channel row by name, when present.
	pub fn Channel(
		&self,

		Name:&str,
	) -> Option<&super::VSCodeProtocolChannel::Type> {
		self.Channels.iter().find(|Each| Each.Name == Name)
	}

	/// The proxy shape names in declaration order.
	pub fn Proxy_Order_Names(&self) -> Vec<String> {
		self.ProxyOrder.iter().map(|Each| Each.Name.clone()).collect()
	}
}

/// Read the typed protocol fact from the knowledge store.
///
/// # Errors
///
/// Returns a message when the inventory row is absent or any family cannot be
/// read or decoded.
pub fn Read(Store:&std::path::Path) -> Result<Fact, String> {

	let Inventory = super::VSCodeProtocolInventory::Read(Store)?;

	let Some(Inventory) = Inventory.into_iter().next() else {
		return Err(String::from(
			"vscode protocol fact is absent from the store (no VSCodeProtocolInventory row); run `Rest Inspect Fact`",
		));
	};

	Ok(Fact {
		Channels:super::VSCodeProtocolChannel::Read(Store)?,

		Shapes:super::VSCodeProtocolShape::Read(Store)?,

		Methods:super::VSCodeProtocolMethod::Read(Store)?,

		Aliases:super::VSCodeProtocolAlias::Read(Store)?,

		ProxyOrder:super::VSCodeProtocolProxyOrder::Read(Store)?,

		Proxies:super::VSCodeProtocolProxy::Read(Store)?,

		Inventory,
	})
}

/// One deterministic serialization of the typed protocol aggregate.
///
/// # Errors
///
/// Returns a message when the fact is absent or cannot be serialized.
pub fn Canonical_Text(Store:&std::path::Path) -> Result<String, String> {

	let Fact = Read(Store)?;

	serde_json::to_string(&Fact)
		.map_err(|Why| format!("vscode protocol fact: {Why}"))
}
