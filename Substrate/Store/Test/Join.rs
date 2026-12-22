//! # LibraryStore::Test::Join: the N2 joins over synthetic typed rows
//!
//! ## Contract
//!
//! - `Join::Proxy_Methods(<Proxies>, <Schemas>)` MUST emit one surface per
//!   matching interface method and skip non-method members.
//! - `Join::Command_Routes(<Routes>, <Commands>)` MUST join a route to its
//!   command source and MUST emit no row for a route without a command.
//! - `Join::S2_From_Surfaces(<Surfaces>)` MUST group invocations into one
//!   sequence per plane and derive one flow per sequence.
//! - `Join::Shapes_From_Schemas(<Schemas>)` MUST map an interface with members
//!   to a `Shape` (arity 1) and an enum to an `Atom` (arity 0).
//! - `Join::Service_Boundaries(<Boundaries>, <Services>)` MUST emit a row only
//!   when the named service exists.
//!
//! ## Limits
//!
//! - All rows are synthetic fixtures; no store is opened, and only the listed
//!   join pairs are covered.
//! - The tests assert the specific derived ids and fields, not join ordering
//!   across multiple inputs.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::path::Path;

use LibraryStore::{Command, Proxy, Route, Schema, Service};

#[test]
fn Proxy_Methods_Emits_One_Surface_Per_Interface_Method() {
	let Proxy = Proxy::Type {
		Derivation:String::from("oxc:proxy"),

		ID:String::from("MainThreadStatusbar"),

		Interface:String::from("IStatusbar"),

		Line:Some(12),

		Module:String::from("src/vs/workbench/api/common/extHostStatusbar.ts"),

		Side:String::from("browser"),

		SourceSha256:None,
	};

	let Schema = Schema::Type {
		Derivation:String::from("oxc:schema"),

		Extends:Vec::new(),

		Holes:Vec::new(),

		ID:String::from(
			"src/vs/workbench/services/statusbar/common/statusbar.ts#\
			 IStatusbar",
		),

		Kind:String::from("interface"),

		Line:Some(4),

		Members:vec![
			Schema::Member {
				Name:String::from("setEntry"),

				Kind:String::from("method"),

				Signature:String::from(
					"setEntry(entry: IStatusbarEntry): void",
				),
			},
			Schema::Member {
				Name:String::from("isVisible"),

				Kind:String::from("property"),

				Signature:String::from("isVisible: boolean"),
			},
		],

		Module:String::from(
			"src/vs/workbench/services/statusbar/common/statusbar.ts",
		),

		Name:String::from("IStatusbar"),

		Side:String::from("browser"),

		SourceSha256:None,
	};

	let Rows = LibraryStore::Join::Proxy_Methods(&[Proxy], &[Schema]);

	assert_eq!(
		Rows.len(),

		1,

		"only method members become surfaces: {:?}",

		Rows.iter().map(|Each| &Each.ID).collect::<Vec<_>>()
	);

	assert_eq!(Rows[0].ID, "Proxy/proxy-method/MainThreadStatusbar/setEntry");

	assert_eq!(Rows[0].Method, "setEntry");

	assert_eq!(Rows[0].Provider, "Unknown");

	assert_eq!(Rows[0].Plane, "Proxy");

	assert!(
		LibraryStore::Mechanism::Planes.contains(&Rows[0].Plane.as_str()),

		"Proxy plane must be in Mechanism::Planes"
	);

	assert!(
		LibraryStore::Mechanism::Defaults().iter().any(|Each| {
			Each.ID == Rows[0].Mechanism && Each.Plane == Rows[0].Plane
		}),

		"proxy-method must be a declared Mechanism row"
	);
}

#[test]
fn Command_Routes_Join_Routes_To_Their_Command_Source() {

	let Routes = Route::Defaults();

	let Command = Command::Type {
		Derivation:String::from("oxc:command"),

		ID:String::from("workbench.action.files.openFile"),

		Line:Some(40),

		Module:String::from(
			"src/vs/workbench/browser/actions/workspaceActions.ts",
		),

		Side:String::from("browser"),

		SourceSha256:None,
	};

	let Rows = LibraryStore::Join::Command_Routes(&Routes, &[Command]);

	assert_eq!(Rows.len(), 1);

	assert_eq!(Rows[0].ID, "Route/route/workbench.action.files.openFile");

	assert_eq!(Rows[0].Signature, "OpenFile");

	assert_eq!(Rows[0].Owner, "Mountain");

	assert_eq!(
		Rows[0].Source,

		"src/vs/workbench/browser/actions/workspaceActions.ts:40"
	);
}

#[test]
fn A_Route_Without_Its_Command_Produces_No_Row() {

	let Rows = LibraryStore::Join::Command_Routes(&Route::Defaults(), &[]);

	assert!(Rows.is_empty());
}

#[test]
fn S2_From_Surfaces_Groups_Invocations_Into_Plane_Sequences() {

	let Row = |Plane:&str, Mechanism:&str, Key:&str, Method:&str| {
		let Plane = String::from(Plane);

		let Mechanism = String::from(Mechanism);

		let Key = String::from(Key);

		let Method = String::from(Method);

		LibraryStore::Surface::Type {
			Derivation:String::from("test"),

			ID:LibraryStore::Surface::Id_Of(&Plane, &Mechanism, &Key, &Method),

			Key,

			Mechanism,

			Method,

			Owner:String::new(),

			Plane,

			Provider:String::from("Unknown"),

			Signature:String::new(),

			Source:String::from("fixture.ts:1"),

			Status:String::from("Derived"),
		}
	};

	let Surfaces = vec![
		Row("RendererMain", "ipcRenderer", "vscode:message", "invoke"),

		Row("RendererMain", "channel-call", "statusbar:set", ""),

		Row("RendererExtHost", "vscode-api", "workspace.openTextDocument", ""),
	];

	let S2 = LibraryStore::Join::S2_From_Surfaces(&Surfaces);

	assert_eq!(S2.Invocations.len(), 3);

	assert_eq!(S2.Sequences.len(), 2);

	let Main = S2
		.Sequences
		.iter()
		.find(|Each| Each.ID == "S2Sequence/RendererMain")
		.expect("one sequence per plane");

	assert_eq!(Main.Steps.len(), 2);

	assert!(
		LibraryStore::S2::Sequence::Validate(Path::new(""), Main).is_ok(),

		"the derived sequence validates"
	);

	let Invocation = S2
		.Invocations
		.iter()
		.find(|Each| {
			Each.ID
				== "Invocation/RendererMain/ipcRenderer/vscode:message/invoke"
		})
		.expect("the ipcRenderer call is an invocation");

	assert_eq!(Invocation.Sequence, "S2Sequence/RendererMain");

	assert_eq!(
		Invocation.Args,

		vec![String::from("vscode:message"), String::from("invoke")]
	);

	assert!(
		LibraryStore::S2::Invocation::Validate(Path::new(""), Invocation).is_ok(),

		"the derived invocation validates"
	);

	let Flows = LibraryStore::Join::Flows_From_Sequences(&S2.Sequences);

	assert_eq!(Flows.len(), 2);

	let Flow = Flows
		.iter()
		.find(|Each| Each.ID == "S2Flow/RendererMain")
		.expect("one flow per sequence");

	assert_eq!(Flow.Element, "Rest");

	assert_eq!(Flow.Steps, vec![String::from("S2Sequence/RendererMain")]);

	assert_eq!(Flow.Region, Main.Region);

	assert!(
		LibraryStore::S2::Flow::Validate(Path::new(""), Flow).is_ok(),

		"the derived flow validates"
	);
}

#[test]
fn Shapes_From_Schemas_Maps_Declarations_To_Atoms_And_Shapes() {

	let Interface = Schema::Type {
		Derivation:String::from("oxc:schema"),

		Extends:Vec::new(),

		Holes:Vec::new(),

		ID:String::from("src/statusbar.ts#IStatusbar"),

		Kind:String::from("interface"),

		Line:Some(1),

		Members:vec![Schema::Member {
			Name:String::from("setEntry"),

			Kind:String::from("method"),

			Signature:String::from("setEntry(e: Entry): void"),
		}],

		Module:String::from("src/statusbar.ts"),

		Name:String::from("IStatusbar"),

		Side:String::from("browser"),

		SourceSha256:Some(String::from("abc")),
	};

	let Enum = Schema::Type {
		Derivation:String::from("oxc:schema"),

		Extends:Vec::new(),

		Holes:Vec::new(),

		ID:String::from("src/statusbar.ts#EntryKind"),

		Kind:String::from("enum"),

		Line:Some(9),

		Members:Vec::new(),

		Module:String::from("src/statusbar.ts"),

		Name:String::from("EntryKind"),

		Side:String::from("browser"),

		SourceSha256:None,
	};

	let Rows = LibraryStore::Join::Shapes_From_Schemas(&[Interface, Enum]);

	assert_eq!(Rows.len(), 2);

	let Shape = Rows.iter().find(|Each| Each.Name == "IStatusbar").unwrap();

	assert_eq!(Shape.ID, "S2Shape/IStatusbar");

	assert_eq!(Shape.Kind, "Shape");

	assert_eq!(Shape.Arity, 1);

	assert!(LibraryStore::S2::Shape::Validate(Path::new(""), Shape).is_ok());

	let Atom = Rows.iter().find(|Each| Each.Name == "EntryKind").unwrap();

	assert_eq!(Atom.Kind, "Atom");

	assert_eq!(Atom.Arity, 0);
}

#[test]
fn Service_Boundaries_Join_Only_When_The_Service_Exists() {

	let Boundary = LibraryStore::Boundary::Type {
		Channels:vec![String::from("statusbar:set")],

		Holes:0,

		Proxies:Vec::new(),

		Schemas:Vec::new(),

		Service:String::from("Svc/Statusbar"),
	};

	let Empty = LibraryStore::Join::Service_Boundaries(&[Boundary.clone()], &[]);

	assert!(Empty.is_empty());

	let Service = Service::Type {
		Dependents:0,

		Derivation:String::from("oxc:service"),

		ID:String::from("Svc/Statusbar"),

		Line:Some(9),

		Module:String::from(
			"src/vs/workbench/services/statusbar/common/statusbar.ts",
		),

		Resolution:Service::Resolution {
			Evidence:String::from("registerSingleton(...)"),

			Key:String::from("Id"),

			Mechanism:String::from("registerSingleton"),

			Module:String::from(
				"vs/platform/instantiation/common/instantiation.ts",
			),
		},

		Side:String::from("browser"),

		SourceSha256:None,

		Symbol:String::from("StatusbarService"),

		Type:String::new(),
	};

	let Rows = LibraryStore::Join::Service_Boundaries(&[Boundary], &[Service]);

	assert_eq!(Rows.len(), 1);

	assert_eq!(Rows[0].ID, "Boundary/boundary/Svc/Statusbar");

	assert_eq!(Rows[0].Signature, "statusbar:set");

	assert_eq!(Rows[0].Owner, "StatusbarService");
}
