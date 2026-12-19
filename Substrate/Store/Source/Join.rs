//! # Store::Join: N2 joins that turn typed rows into surface rows
//!
//! ## Contract
//!
//! - `Proxy_Methods` MUST resolve a proxy's `Interface` against `Schema`
//!   declarations to one surface per method.
//! - `Command_Routes` MUST join a `Route` to its `Command` with module and line
//!   as source; `Service_Boundaries` MUST join a `Boundary` to its `Service`
//!   with channels as signature.
//! - A proxy without interface declaration, a route without command, or a
//!   boundary without service MUST produce no row (a census hole, not a guess).
//!
//! ## Limits
//!
//! - Derived surface rows only; each join is one table scan and the census
//!   counts joined rows.
//! - No prose census.

use crate::{
	Boundary,
	Command,
	Proxy,
	Route,
	S2,
	Schema,
	Service,
	Surface,
};

/// The S2 rows derived from one surface inventory.
pub struct Surface_S2 {
	/// One invocation per derived surface, ordered per plane.
	pub Invocations:Vec<S2::Invocation::Type>,

	/// One sequence per plane, its steps the plane's invocation ids.
	pub Sequences:Vec<S2::Sequence::Type>,
}

/// Derive `S2Invocation` and `S2Sequence` rows from the surface inventory:
/// surfaces are grouped by plane, sorted by id and numbered per plane; each
/// plane becomes one sequence whose path and cover are the plane's level-1
/// cell (`S2Cell::Key_Of(plane, 1)`).
pub fn S2_From_Surfaces(Surfaces:&[Surface::Type]) -> Surface_S2 {
	let mut By_Plane:bbtree::unsync::BBTreeMap<String, Vec<&Surface::Type>> =
		bbtree::unsync::BBTreeMap::new();

	for Each in Surfaces {
		if Each.Status != "Derived" {
			continue;
		}

		By_Plane.entry(Each.Plane.clone()).or_default().push(Each);
	}

	let mut Invocations:Vec<S2::Invocation::Type> = Vec::new();

	let mut Sequences:Vec<S2::Sequence::Type> = Vec::new();

	for (Plane, mut Row) in By_Plane {
		Row.sort_by(|A, B| A.Id.cmp(&B.Id));

		let Sequence_Id = format!("S2Sequence/{Plane}");

		let mut Steps:Vec<String> = Vec::new();

		for (Index, Each) in Row.iter().enumerate() {
			let Id = format!("Invocation/{}", Each.Id);

			let mut Args:Vec<String> = Vec::new();

			if !Each.Key.is_empty() {
				Args.push(Each.Key.clone());
			}

			if !Each.Method.is_empty() {
				Args.push(Each.Method.clone());
			}

			let mut Invocation = S2::Invocation::Type {
				Args,

				Digest:String::new(),

				Id:Id.clone(),

				Result:String::new(),

				Seq:(Index + 1) as u64,

				Sequence:Sequence_Id.clone(),

				Shape:format!("S2Shape/{}", Each.Mechanism),

				Site:Each.Source.clone(),
			};

			Invocation.Digest = S2::Invocation::Digest_For(&Invocation);

			Steps.push(Id);

			Invocations.push(Invocation);
		}

		let mut Sequence = S2::Sequence::Type {
			Digest:String::new(),

			Id:Sequence_Id,

			Path:crate::S2::Cell::Key_Of_Path(&["Plane", &Plane])
				.unwrap_or_else(|_| crate::S2::Cell::Key_Of(&Plane, 1)),

			Region:String::new(),

			Steps,
		};

		Sequence.Region = crate::S2::Reflow::Cover(&crate::S2::Reflow::Path_Cells(
			&Sequence.Path,
		));

		Sequence.Digest = S2::Sequence::Digest_For(&Sequence);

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

		let Decl = S!(Let_Some(
			Schemas.iter().find(|One| {
				One.Id == Each.Interface
					|| One.Name == Each.Interface
					|| One.Id.ends_with(&format!("#{}", Each.Interface))
			}),
			Decl,
			{
				continue;
			}
		));

		for Member in &Decl.Members {
			if Member.Kind != "method" && Member.Kind != "call" {
				continue;
			}

			let Key = Each.Id.clone();

			let Method = Member.Name.clone();

			Out.push(Surface::Type {
				Derivation:String::from("join:proxy-schema"),

				Id:Surface::Id_Of(&Plane, &Mechanism, &Key, &Method),

				Key,

				Mechanism:Mechanism.clone(),

				Method,

				Owner:String::new(),

				Plane:Plane.clone(),

				Provider:String::from("Unknown"),

				Signature:Member.Signature.clone(),

				Source:format!("{}:{}", Each.Module, Each.Line.unwrap_or(0)),

				Status:String::from("Derived"),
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
		let Command = S!(Let_Some(
			Commands.iter().find(|One| One.Id == Each.Command),
			Command,
			{
				continue;
			}
		));

		Out.push(Surface::Type {
			Derivation:String::from("join:command-route"),

			Id:Surface::Id_Of(&Plane, &Mechanism, &Each.Command, ""),

			Key:Each.Command.clone(),

			Mechanism:Mechanism.clone(),

			Method:String::new(),

			Owner:Each.Owner.clone(),

			Plane:Plane.clone(),

			Provider:String::from("Unknown"),

			Signature:Each.Handler.clone(),

			Source:format!("{}:{}", Command.Module, Command.Line.unwrap_or(0)),

			Status:String::from("Derived"),
		});
	}

	Out.sort_by(|A, B| A.Id.cmp(&B.Id));

	Out
}

/// One `S2Flow` per sequence: the flow's step is the sequence, its path and
/// cover are the sequence's, its element the sequence's plane (the
/// `S2Sequence/` prefix stripped).
pub fn Flows_From_Sequences(
	Sequences:&[S2::Sequence::Type],
) -> Vec<S2::Flow::Type> {
	let mut Out:Vec<S2::Flow::Type> = Vec::new();

	for Each in Sequences {
		let Plane =
			Each.Id.strip_prefix("S2Sequence/").unwrap_or(&Each.Id).to_string();

		let mut Flow = S2::Flow::Type {
			Checks:Vec::new(),

			Digest:String::new(),

			Element:String::from("Rest"),

			Id:format!("S2Flow/{Plane}"),

			Inputs:Vec::new(),

			Outputs:Vec::new(),

			Parent:String::new(),

			Path:Each.Path.clone(),

			Reducer:String::from("FlowProjection::Project"),

			Region:Each.Region.clone(),

			Steps:vec![Each.Id.clone()],
		};

		Flow.Digest = S2::Flow::Digest_For(&Flow);

		Out.push(Flow);
	}

	Out.sort_by(|A, B| A.Id.cmp(&B.Id));

	Out
}

/// One `S2Shape` per schema declaration: interfaces/types/classes become
/// `Shape`, enums become `Atom`; arity is the member count, the cover/path is
/// the name's level-4 cell, the emit digest is the declaration's identity.
pub fn Shapes_From_Schemas(Schemas:&[Schema::Type]) -> Vec<S2::Shape::Type> {
	let mut Out:Vec<S2::Shape::Type> = Vec::new();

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

		let Cell = crate::S2::Cell::Key_Of_Path(&[&Each.Module, &Each.Name])
			.unwrap_or_else(|_| crate::S2::Cell::Key_Of(&Each.Name, 4));

		let mut Shape = S2::Shape::Type {
			Arity:Each.Members.len() as u16,

			Digest:String::new(),

			Emit_Digest:Emit,

			Id:format!("S2Shape/{}", Each.Name),

			Kind:String::from(Kind),

			Name:Each.Name.clone(),

			Path:Cell.clone(),

			Region:Cell.clone(),

			Status:String::from("Draft"),
		};

		Shape.Digest = S2::Shape::Digest_For(&Shape);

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
		let Service = S!(Let_Some(
			Services.iter().find(|One| One.Id == Each.Service),
			Service,
			{
				continue;
			}
		));

		Out.push(Surface::Type {
			Derivation:String::from("join:service-boundary"),

			Id:Surface::Id_Of(&Plane, &Mechanism, &Each.Service, ""),

			Key:Each.Service.clone(),

			Mechanism:Mechanism.clone(),

			Method:String::new(),

			Owner:Service.Symbol.clone(),

			Plane:Plane.clone(),

			Provider:String::from("Unknown"),

			Signature:Each.Channels.join(","),

			Source:format!("{}:{}", Service.Module, Service.Line.unwrap_or(0)),

			Status:String::from("Derived"),
		});
	}

	Out.sort_by(|A, B| A.Id.cmp(&B.Id));

	Out
}
