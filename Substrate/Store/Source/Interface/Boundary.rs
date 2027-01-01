//! # LibraryStore::Interface::Boundary: one IPC boundary per service, with its holes
//!
//! ## Contract
//!
//! - `Boundary` rows `{ Service, Channels, Proxies, Schemas, Holes }` MUST be
//!   derived from `Service`, `Channel`, `Proxy` and `Schema`, keyed by service
//!   key.
//! - Rows MUST be declared through `Family!` (`Projection: "boundaries"`,
//!   `Key_Mode: Summary`); a boundary without a service MUST be refused.
//!
//! ## Limits
//!
//! - Channels name the service id, proxies its interface, schemas its symbol;
//!   holes count unresolved schema holes.
//! - Derived rows only.

Family! {

	Boundary,

	Schema: "Land.Knowledge.Boundary/dev",

	Table: Tabular::Storage::Table::Model::Boundary::Boundary::Const,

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
pub fn Derive(Store: &std::path::Path) -> Result<Vec<Type>, String> {
	let Services = crate::Contract::Service::Read(Store)?;

	let Channels = S!(crate::Contract::Channel::Read(Store) |> Default);

	let Proxies = S!(crate::Contract::Proxy::Read(Store) |> Default);

	let Schemas = S!(crate::Contract::Schema::Read(Store) |> Default);

	let mut Out = Vec::new();

	for Service in &Services {
		let Own_Channels: Vec<String> = Channels
			.iter()
			.filter(|Each| Each.Service == Service.ID)
			.map(|Each| Each.ID.clone())
			.collect();

		let Own_Proxies: Vec<String> = Proxies
			.iter()
			.filter(|Each| Each.Interface == Service.Symbol)
			.map(|Each| Each.ID.clone())
			.collect();

		let Stripped = Service.Symbol.strip_prefix('I').filter(|Rest| {
			Rest.chars().next().map(|Each| Each.is_uppercase()).unwrap_or(false)
		});

		let Own_Schemas: Vec<&crate::Contract::Schema::Type> = Schemas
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

		Out.push(Type {
			Channels: Own_Channels,

			Holes: {
				let Eliminated: usize =
					Own_Schemas.iter().map(|Each| Each.Holes.len()).sum();

				Eliminated
			},

			Proxies: Own_Proxies,

			Schemas: Own_Schemas.iter().map(|Each| Each.ID.clone()).collect(),

			Service: Service.Key(),
		});
	}

	crate::Foundation::Family::Sort_By::Fn(&mut Out, |Each| {
		Each.Service.clone()
	});

	Ok(Out)
}
