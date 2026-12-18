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

use crate::{
	Boundary, Command, Proxy, Route, S2Invocation, S2Sequence, S2Shape, Schema, Service,
	Surface,
};

/// The S2 rows derived from one surface inventory.
pub struct Surface_S2 {
	/// One invocation per derived surface, ordered per plane.
	pub Invocations:Vec<S2Invocation::Type>,

	/// One sequence per plane, its steps the plane's invocation ids.
	pub Sequences:Vec<S2Sequence::Type>,
}

/// Derive `S2Invocation` and `S2Sequence` rows from the surface inventory:
/// surfaces are grouped by plane, sorted by id and numbered per plane; each
/// plane becomes one sequence whose path and cover are the face-0 root.
pub fn S2_From_Surfaces(Surfaces:&[Surface::Type]) -> Surface_S2 {
	let Root = crate::S2Cell::Key(1u64 << 60);

	let mut By_Plane:std::collections::BTreeMap<String, Vec<&Surface::Type>> =
		std::collections::BTreeMap::new();

	for Each in Surfaces {
		if Each.Status != "Derived" {
			continue;
		}

		By_Plane
			.entry(Each.Plane.clone())
			.or_default()
			.push(Each);
	}

	let mut Invocations:Vec<S2Invocation::Type> = Vec::new();

	let mut Sequences:Vec<S2Sequence::Type> = Vec::new();

	for (Plane, mut Rows) in By_Plane {
		Rows.sort_by(|A, B| A.Id.cmp(&B.Id));

		let Sequence_Id = format!("S2Sequence/{Plane}");

		let mut Steps:Vec<String> = Vec::new();

		for (Index, Each) in Rows.iter().enumerate() {
			let Id = format!("Invocation/{}", Each.Id);

			let mut Args:Vec<String> = Vec::new();

			if !Each.Key.is_empty() {
				Args.push(Each.Key.clone());
			}

			if !Each.Method.is_empty() {
				Args.push(Each.Method.clone());
			}

			let mut Invocation = S2Invocation::Type {
				Id:Id.clone(),

				Shape:format!("S2Shape/{}", Each.Mechanism),

				Site:Each.Source.clone(),

				Args,

				Result:String::new(),

				Sequence:Sequence_Id.clone(),

				Seq:(Index + 1) as u64,

				Digest:String::new(),
			};

			Invocation.Digest = S2Invocation::Digest_For(&Invocation);

			Steps.push(Id);

			Invocations.push(Invocation);
		}

		let mut Sequence = S2Sequence::Type {
			Id:Sequence_Id,

			Path:Root.clone(),

			Steps,

			Region:Root.clone(),

			Digest:String::new(),
		};

		Sequence.Digest = S2Sequence::Digest_For(&Sequence);

		Sequences.push(Sequence);
	}

	Invocations.sort_by(|A, B| A.Id.cmp(&B.Id));

	Sequences.sort_by(|A, B| A.Id.cmp(&B.Id));

	Surface_S2 { Invocations, Sequences }
}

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

/// One `S2Shape` per schema declaration: interfaces/types/classes become
/// `Shape`, enums become `Atom`; arity is the member count, the cover/path is
/// the face-0 root, the emit digest is the declaration's identity.
pub fn Shapes_From_Schemas(Schemas:&[Schema::Type]) -> Vec<S2Shape::Type> {
	let Root = crate::S2Cell::Key(1u64 << 60);

	let mut Out:Vec<S2Shape::Type> = Vec::new();

	for Each in Schemas {
		let Kind = match Each.Kind.as_str() {
			"enum" => "Atom",

			_ => "Shape",
		};

		let Emit = crate::Seal::Digest(&[
			&Each.Id,
			&Each.Name,
			Each.SourceSha256.as_deref().unwrap_or(""),
		]);

		let mut Shape = S2Shape::Type {
			Id:format!("S2Shape/{}", Each.Name),

			Name:Each.Name.clone(),

			Kind:String::from(Kind),

			Region:Root.clone(),

			Path:Root.clone(),

			Arity:Each.Members.len() as u16,

			Emit_Digest:Emit,

			Status:String::from("Draft"),

			Digest:String::new(),
		};

		Shape.Digest = S2Shape::Digest_For(&Shape);

		Out.push(Shape);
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
