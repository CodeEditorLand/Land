//! # LibraryStore::Lifecycle::Position::Derive: compute the position rows from the source tables: derived facts vs authored implementations (routes, capabilities, machines)

/// Compute the position rows from the source tables: derived facts vs authored
/// implementations (routes, capabilities, machines).
pub fn Fn(Store: &std::path::Path) -> Result<Vec<Type>, String> {
	let Commands = S!(crate::Contract::Command::Read(Store) |> Default).len();

	let Routes = S!(crate::Contract::Route::Read(Store) |> Default).len();

	let Services = S!(crate::Contract::Service::Read(Store) |> Default).len();

	let Capabilities =
		S!(crate::Contract::Capability::Read(Store) |> Default).len();

	let Channels = S!(crate::Contract::Channel::Read(Store) |> Default).len();

	let Proxies = S!(crate::Contract::Proxy::Read(Store) |> Default).len();

	let Schemas = S!(crate::Contract::Schema::Read(Store) |> Default).len();

	let Machines = S!(crate::Lifecycle::Machine::Read(Store) |> Default).len();

	let StateFamilies =
		S!(crate::Lifecycle::StateFamily::Read(Store) |> Default).len();

	let Events = S!(crate::Lifecycle::Event::Read(Store) |> Default).len();

	Ok(vec![
		Row::Fn("commands", Commands, Commands, Routes, Routes),
		Row::Fn("services", Services, Services, Capabilities, Capabilities),
		Row::Fn("channels", Channels, Channels, 0, 0),
		Row::Fn("proxies", Proxies, Proxies, 0, 0),
		Row::Fn("schemas", Schemas, Schemas, 0, 0),
		Row::Fn("machines", 0, Machines, Machines, Machines),
		Row::Fn("statefamilies", StateFamilies, StateFamilies, 0, 0),
		Row::Fn("events", Events, Events, 0, 0),
	])
}

use super::*;
