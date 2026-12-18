//! Join: the N2 joins over synthetic typed rows (proxy -> schema methods,
//! route -> command, boundary -> service).

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

use Store::{Command, Proxy, Route, Schema, Service};

#[test]
fn Proxy_Methods_Emits_One_Surface_Per_Interface_Method() {
	let Proxy = Proxy::Type {
		Id:String::from("MainThreadStatusbar"),

		Interface:String::from("IStatusbar"),

		Module:String::from("src/vs/workbench/api/common/extHostStatusbar.ts"),

		Line:Some(12),

		SourceSha256:None,

		Side:String::from("browser"),

		Derivation:String::from("oxc:proxy"),
	};

	let Schema = Schema::Type {
		Id:String::from(
			"src/vs/workbench/services/statusbar/common/statusbar.ts#\
			 IStatusbar",
		),

		Kind:String::from("interface"),

		Name:String::from("IStatusbar"),

		Module:String::from(
			"src/vs/workbench/services/statusbar/common/statusbar.ts",
		),

		Line:Some(4),

		SourceSha256:None,

		Side:String::from("browser"),

		Extends:Vec::new(),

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

		Holes:Vec::new(),

		Derivation:String::from("oxc:schema"),
	};

	let Rows = Store::Join::Proxy_Methods(&[Proxy], &[Schema]);

	assert_eq!(
		Rows.len(),
		1,
		"only method members become surfaces: {:?}",
		Rows.iter().map(|Each| &Each.Id).collect::<Vec<_>>()
	);

	assert_eq!(Rows[0].Id, "Proxy/proxy-method/MainThreadStatusbar/setEntry");

	assert_eq!(Rows[0].Method, "setEntry");

	assert_eq!(Rows[0].Provider, "Unknown");
}

#[test]
fn Command_Routes_Join_Routes_To_Their_Command_Source() {
	let Routes = Route::Defaults();

	let Command = Command::Type {
		Id:String::from("workbench.action.files.openFile"),

		Module:String::from(
			"src/vs/workbench/browser/actions/workspaceActions.ts",
		),

		Line:Some(40),

		SourceSha256:None,

		Side:String::from("browser"),

		Derivation:String::from("oxc:command"),
	};

	let Rows = Store::Join::Command_Routes(&Routes, &[Command]);

	assert_eq!(Rows.len(), 1);

	assert_eq!(Rows[0].Id, "Route/route/workbench.action.files.openFile");

	assert_eq!(Rows[0].Signature, "OpenFile");

	assert_eq!(Rows[0].Owner, "Mountain");

	assert_eq!(
		Rows[0].Source,
		"src/vs/workbench/browser/actions/workspaceActions.ts:40"
	);
}

#[test]
fn A_Route_Without_Its_Command_Produces_No_Row() {
	let Rows = Store::Join::Command_Routes(&Route::Defaults(), &[]);

	assert!(Rows.is_empty());
}

#[test]
fn Service_Boundaries_Join_Only_When_The_Service_Exists() {
	let Boundary = Store::Boundary::Type {
		Service:String::from("Svc/Statusbar"),

		Channels:vec![String::from("statusbar:set")],

		Proxies:Vec::new(),

		Schemas:Vec::new(),

		Holes:0,
	};

	let None = Store::Join::Service_Boundaries(&[Boundary.clone()], &[]);

	assert!(None.is_empty());

	let Service = Service::Type {
		Id:String::from("Svc/Statusbar"),

		Symbol:String::from("StatusbarService"),

		Type:String::new(),

		Module:String::from(
			"src/vs/workbench/services/statusbar/common/statusbar.ts",
		),

		Line:Some(9),

		Side:String::from("browser"),

		Dependents:0,

		Resolution:Service::Resolution::default(),

		Derivation:String::from("oxc:service"),
	};

	let Rows = Store::Join::Service_Boundaries(&[Boundary], &[Service]);

	assert_eq!(Rows.len(), 1);

	assert_eq!(Rows[0].Id, "Boundary/boundary/Svc/Statusbar");

	assert_eq!(Rows[0].Signature, "statusbar:set");

	assert_eq!(Rows[0].Owner, "StatusbarService");
}
