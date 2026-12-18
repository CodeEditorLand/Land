//! # Store::Join: N2 joins that turn typed rows into surface rows
//!
//! ## What this is
//!
//! Three joins over the typed store rows:
//!
//! - `Proxy_Methods`: a proxy's `Interface` resolved against the `Schema`
//!   declarations -> one surface per interface method
//!   (`Proxy/proxy-method/<proxy>/<method>`).
//! - `Command_Routes`: a `Route` joined to the `Command` it serves -> one
//!   surface per routed command (`Route/route/<command>`), with the command's
//!   module and line as source.
//! - `Service_Boundaries`: a `Boundary` joined to its `Service` -> one surface
//!   per boundary (`Boundary/boundary/<service>`), with the boundary's channels
//!   as signature.
//!
//! ## Why it exists
//!
//! The census joins (N2) were prose: proxies without methods, routes without
//! commands, boundaries without services were invisible. As derived surface
//! rows, each join is one table scan and the census counts the joined rows.
//!
//! ## What it refuses
//!
//! - A proxy whose interface has no declaration, a route whose command is
//!   absent, or a boundary whose service is absent: no row (the gap is a census
//!   hole, not a guess).

use crate::{Boundary, Command, Proxy, Route, Schema, Service, Surface};

/// One surface per method of every proxy's resolved interface declaration.
pub fn Proxy_Methods(
	Proxies:&[Proxy::Type],

	Schemas:&[Schema::Type],
) -> Vec<Surface::Type> {
	let mut Out:Vec<Surface::Type> = Vec::new();

	let Plane = String::from("Proxy");

	let Mechanism = String::from("proxy-method");

	for Each in Proxies {
		if Each.Interface.is_empty() {
			continue;
		}

		let Some(Decl) = Schemas.iter().find(|One| {
			One.Id == Each.Interface
				|| One.Name == Each.Interface
				|| One.Id.ends_with(&format!("#{}", Each.Interface))
		}) else {
			continue;
		};

		for Member in &Decl.Members {
			if Member.Kind != "method" && Member.Kind != "call" {
				continue;
			}

			let Key = Each.Id.clone();

			let Method = Member.Name.clone();

			Out.push(Surface::Type {
				Id:Surface::Id_Of(&Plane, &Mechanism, &Key, &Method),

				Plane:Plane.clone(),

				Mechanism:Mechanism.clone(),

				Key,

				Method,

				Signature:Member.Signature.clone(),

				Owner:String::new(),

				Provider:String::from("Unknown"),

				Source:format!("{}:{}", Each.Module, Each.Line.unwrap_or(0)),

				Status:String::from("Derived"),

				Derivation:String::from("join:proxy-schema"),
			});
		}
	}

	Out.sort_by(|A, B| A.Id.cmp(&B.Id));

	Out
}

/// One surface per route joined to the command it serves.
pub fn Command_Routes(
	Routes:&[Route::Type],

	Commands:&[Command::Type],
) -> Vec<Surface::Type> {
	let mut Out:Vec<Surface::Type> = Vec::new();

	let Plane = String::from("Route");

	let Mechanism = String::from("route");

	for Each in Routes {
		let Some(Command) = Commands.iter().find(|One| One.Id == Each.Command)
		else {
			continue;
		};

		Out.push(Surface::Type {
			Id:Surface::Id_Of(&Plane, &Mechanism, &Each.Command, ""),

			Plane:Plane.clone(),

			Mechanism:Mechanism.clone(),

			Key:Each.Command.clone(),

			Method:String::new(),

			Signature:Each.Handler.clone(),

			Owner:Each.Owner.clone(),

			Provider:String::from("Unknown"),

			Source:format!("{}:{}", Command.Module, Command.Line.unwrap_or(0)),

			Status:String::from("Derived"),

			Derivation:String::from("join:command-route"),
		});
	}

	Out.sort_by(|A, B| A.Id.cmp(&B.Id));

	Out
}

/// One surface per boundary joined to its service.
pub fn Service_Boundaries(
	Boundaries:&[Boundary::Type],

	Services:&[Service::Type],
) -> Vec<Surface::Type> {
	let mut Out:Vec<Surface::Type> = Vec::new();

	let Plane = String::from("Boundary");

	let Mechanism = String::from("boundary");

	for Each in Boundaries {
		let Some(Service) = Services.iter().find(|One| One.Id == Each.Service)
		else {
			continue;
		};

		Out.push(Surface::Type {
			Id:Surface::Id_Of(&Plane, &Mechanism, &Each.Service, ""),

			Plane:Plane.clone(),

			Mechanism:Mechanism.clone(),

			Key:Each.Service.clone(),

			Method:String::new(),

			Signature:Each.Channels.join(","),

			Owner:Service.Symbol.clone(),

			Provider:String::from("Unknown"),

			Source:format!("{}:{}", Service.Module, Service.Line.unwrap_or(0)),

			Status:String::from("Derived"),

			Derivation:String::from("join:service-boundary"),
		});
	}

	Out.sort_by(|A, B| A.Id.cmp(&B.Id));

	Out
}
