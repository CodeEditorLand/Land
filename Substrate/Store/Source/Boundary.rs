//! # Store::Boundary: one IPC boundary per service, with its holes
//!
//! ## What this is
//!
//! `Boundary` rows: `{ Service, Channels, Proxies, Schemas, Holes }` - derived
//! from the `Service`, `Channel`, `Proxy` and `Schema` tables: one boundary per
//! service row, keyed by the service row's key (`Service::Key()`): the
//! channels whose handler names the service id, the proxies whose interface
//! is its symbol, the schemas that declare its symbol, and the number of holes
//! those schemas still carry.
//!
//! Declared through `Family!` (`Projection: "boundaries"`, `Key_Mode:
//! Summary`).
//!
//! ## What it refuses
//!
//! - A boundary without a service.

Family! {

	Boundary,

	Schema: "Land.Knowledge.Boundary/dev",

	Table: Boundary,

	Title: "Boundaries",

	Projection: "boundaries",

	Key_Mode: Summary,

	Field {
		Service: String,

		Channels: Vec<String>,

		Proxies: Vec<String>,

		Schemas: Vec<String>,

		Holes: usize,
	},

	Key: |Each: &Type| Each.Service.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Service.is_empty() {
			return Err(String::from("a boundary needs a service"));
		}

		Ok(())
	},

	Message: "every boundary names its service, channels, proxies, schemas and hole count",
}

/// Derive one boundary per service row from the service, channel, proxy and
/// schema tables; the boundary's service field is the service row's key.
pub fn Derive(Store:&std::path::Path) -> Result<Vec<Type>, String> {
	let Services = crate::Service::Read(Store)?;

	let Channels = S!(crate::Channel::Read(Store) |> Default);

	let Proxies = S!(crate::Proxy::Read(Store) |> Default);

	let Schemas = S!(crate::Schema::Read(Store) |> Default);

	let mut Out = Vec::new();

	for Service in &Services {
		let Own_Channels:Vec<String> = Channels
			.iter()
			.filter(|Each| Each.Service == Service.Id)
			.map(|Each| Each.Id.clone())
			.collect();

		let Own_Proxies:Vec<String> = Proxies
			.iter()
			.filter(|Each| Each.Interface == Service.Symbol)
			.map(|Each| Each.Id.clone())
			.collect();

		let Stripped = Service.Symbol.strip_prefix('I').filter(|Rest| {
			Rest.chars().next().map(|Each| Each.is_uppercase()).unwrap_or(false)
		});

		let Own_Schemas:Vec<&crate::Schema::Type> = Schemas
			.iter()
			.filter(|Each| {
				Each.Name == Service.Symbol
					|| match Stripped {
						Some(Rest) => Each.Name == Rest,

						None => false,
					}
					|| (!Service.Type.is_empty() && Each.Name == Service.Type)
			})
			.collect();

		let Holes:usize = Own_Schemas.iter().map(|Each| Each.Holes.len()).sum();

		Out.push(Type {
			Service:Service.Key(),

			Channels:Own_Channels,

			Proxies:Own_Proxies,

			Schemas:Own_Schemas.iter().map(|Each| Each.Id.clone()).collect(),

			Holes,
		});
	}

	crate::Family::Sort_By(&mut Out, |Each| Each.Service.clone());

	Ok(Out)
}
