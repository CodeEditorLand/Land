//! # Store::Position: the derived position of each family (derived -> implemented)
//!
//! ## What this is
//!
//! `Position` rows: `{ Family, Discovered, Modelled, Generated, Implemented,
//! Gap }`
//! - one row per family: how many rows the source-derived facts hold
//! (`Discovered`), how many are modelled/generated, how many are implemented by
//! authored rows (routes for commands, capabilities for services, machines for
//! machines), and the gap (`Discovered - Implemented`, saturating).
//!
//! Declared through `Family!` (`Keys: Summary`); `Derive` computes the rows
//! from the source tables and `Position_Consistent` gates the stored table
//! against it.
//!
//! ## What it refuses
//!
//! - A row whose `Gap` is not `Discovered - Implemented` (saturating).

crate::Family! {

	Position,

	Schema: "Land.Knowledge.Position/dev",

	Table: Position,

	Title: "Position",

	Projection: "positions",

	Keys: Summary,

	Fields {
		Family: String,

		Discovered: u64,

		Modelled: u64,

		Generated: u64,

		Implemented: u64,

		Gap: u64,
	},

	Key: |Each: &Type| Each.Family.clone(),

	Defaults: Vec::new(),

	Validate: |_Store: &std::path::Path, Each: &Type| {
		if Each.Family.is_empty() {
			return Err(String::from("a position needs a family"));
		}

		if Each.Gap != Each.Discovered.saturating_sub(Each.Implemented) {
			return Err(format!(
				"position `{}`: gap {} is not discovered {} - implemented {}",

				Each.Family, Each.Gap, Each.Discovered, Each.Implemented
			));
		}

		Ok(())
	},

	Message: "every position row has a family and its gap equals discovered minus implemented",
}

fn Row(
	Family:&str,

	Discovered:usize,

	Modelled:usize,

	Generated:usize,

	Implemented:usize,
) -> Type {
	let Discovered = Discovered as u64;

	let Implemented = Implemented as u64;

	Type {
		Family:String::from(Family),

		Discovered,

		Modelled:Modelled as u64,

		Generated:Generated as u64,

		Implemented,

		Gap:Discovered.saturating_sub(Implemented),
	}
}

/// Compute the position rows from the source tables: derived facts vs authored
/// implementations (routes, capabilities, machines).
pub fn Derive(Store:&std::path::Path) -> Result<Vec<Type>, String> {
	let Commands = crate::Command::Read(Store).unwrap_or_default().len();

	let Routes = crate::Route::Read(Store).unwrap_or_default().len();

	let Services = crate::Service::Read(Store).unwrap_or_default().len();

	let Capabilities = crate::Capability::Read(Store).unwrap_or_default().len();

	let Channels = crate::Channel::Read(Store).unwrap_or_default().len();

	let Proxies = crate::Proxy::Read(Store).unwrap_or_default().len();

	let Schemas = crate::Schema::Read(Store).unwrap_or_default().len();

	let Machines = crate::Machine::Read(Store).unwrap_or_default().len();

	let StateFamilies =
		crate::StateFamily::Read(Store).unwrap_or_default().len();

	let Events = crate::Event::Read(Store).unwrap_or_default().len();

	Ok(vec![
		Row("commands", Commands, Commands, Routes, Routes),
		Row("services", Services, Services, Capabilities, Capabilities),
		Row("channels", Channels, Channels, 0, 0),
		Row("proxies", Proxies, Proxies, 0, 0),
		Row("schemas", Schemas, Schemas, 0, 0),
		Row("machines", 0, Machines, Machines, Machines),
		Row("statefamilies", StateFamilies, StateFamilies, 0, 0),
		Row("events", Events, Events, 0, 0),
	])
}
