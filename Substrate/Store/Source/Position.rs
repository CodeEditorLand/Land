//! # LibraryStore::Position: the derived position of each family (derived -> implemented)
//!
//! ## Contract
//!
//! - `Position` rows `{ Family, Discovered, Modelled, Generated, Implemented,
//!   Gap }` MUST hold one row per family; `Gap` is `Discovered - Implemented`
//!   saturating.
//! - Rows MUST be declared through `Family!` (`Key_Mode: Summary`); `Derive`
//!   MUST compute them from source tables and `Position_Consistent` MUST gate
//!   the stored table.
//! - A row whose `Gap` is not `Discovered - Implemented` MUST be refused.
//!
//! ## Limits
//!
//! - Derived rows only; source tables are the authority.
//! - No hand-maintained position rows.

Family! {

	Position,

	Schema: "Land.Knowledge.Position/dev",

	Table: Position,

	Title: "Position",

	Projection: "positions",

	Key_Mode: Summary,

	Field {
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
		Discovered,

		Family:String::from(Family),

		Gap:Discovered.saturating_sub(Implemented),

		Generated:Generated as u64,

		Implemented,

		Modelled:Modelled as u64,
	}
}

/// Compute the position rows from the source tables: derived facts vs authored
/// implementations (routes, capabilities, machines).
pub fn Derive(Store:&std::path::Path) -> Result<Vec<Type>, String> {

	let Commands = S!(crate::Command::Read(Store) |> Default).len();

	let Routes = S!(crate::Route::Read(Store) |> Default).len();

	let Services = S!(crate::Service::Read(Store) |> Default).len();

	let Capabilities = S!(crate::Capability::Read(Store) |> Default).len();

	let Channels = S!(crate::Channel::Read(Store) |> Default).len();

	let Proxies = S!(crate::Proxy::Read(Store) |> Default).len();

	let Schemas = S!(crate::Schema::Read(Store) |> Default).len();

	let Machines = S!(crate::Machine::Read(Store) |> Default).len();

	let StateFamilies = S!(crate::StateFamily::Read(Store) |> Default).len();

	let Events = S!(crate::Event::Read(Store) |> Default).len();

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
