//! The consumer graph family: service referrers recorded as rows.
//!
//! ## Contract
//!
//! - `Consumer` rows `{ Service, Symbol, Module, Context }` MUST key by
//!   `Service/Module`; the test writes, reads back, pins the key, and checks
//!   refusal without service or module.
//! - A row without a service or module MUST be refused at write.
//!
//! ## Limits
//!
//! - Test fixture only; no production logic.
//! - Pins the consumer family contract.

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

mod Support;

use Support::Fixture;

fn Row(
	Service:&str,
	Symbol:&str,
	Module:&str,
	Context:&str,
) -> LibraryStore::Consumer::Type {
	LibraryStore::Consumer::Type {
		Context:String::from(Context),

		Module:String::from(Module),

		Service:String::from(Service),

		Symbol:String::from(Symbol),
	}
}

#[test]
fn consumers_round_trip_and_refuse_a_missing_service_or_module() {
	let Fixture = Fixture::New("round");

	let Store = Fixture.Store();

	let One = Row(
		"IThing@vs/platform/thing/common/thing.ts",
		"IThing",
		"vs/workbench/contrib/a/browser/a.ts",
		"browser/common",
	);

	assert_eq!(
		One.Key(),
		"IThing@vs/platform/thing/common/thing.ts/vs/workbench/contrib/a/\
		 browser/a.ts"
	);

	LibraryStore::Consumer::Write(&Store, &[One.clone()])
		.expect("writes the consumer");

	let Rows = LibraryStore::Consumer::Read(&Store).expect("reads consumers");

	assert_eq!(Rows, vec![One.clone()]);

	let No_Service =
		LibraryStore::Consumer::Type { Service:String::new(), ..One.clone() };

	assert!(
		LibraryStore::Consumer::Write(&Store, &[No_Service]).is_err(),
		"a consumer needs a service"
	);

	let No_Module =
		LibraryStore::Consumer::Type { Module:String::new(), ..One.clone() };

	assert!(
		LibraryStore::Consumer::Write(&Store, &[No_Module]).is_err(),
		"a consumer needs a module"
	);
}

#[test]
fn derive_records_every_referrer_with_its_context() {
	let One = LibraryStore::Service::Type {
		Dependents:2,

		Derivation:String::from("test"),

		ID:String::from("terminalService"),

		Line:Some(10),

		Module:String::from("vs/platform/terminal/common/terminal.ts"),

		Resolution:LibraryStore::Service::Resolution {
			Evidence:String::from("createDecorator('terminalService')"),

			Key:String::from("Id"),

			Mechanism:String::from("createDecorator"),

			Module:String::from(
				"vs/platform/instantiation/common/instantiation.ts",
			),
		},

		Side:String::from("both"),

		SourceSha256:None,

		Symbol:String::from("ITerminalService"),

		Type:String::new(),
	};

	let mut Files = std::collections::HashSet::new();

	Files.insert(String::from("vs/platform/terminal/common/terminal.ts"));

	Files.insert(String::from("vs/platform/terminal/node/terminalProcess.ts"));

	Files.insert(String::from(
		"vs/workbench/contrib/terminal/browser/terminalView.ts",
	));

	let mut References = std::collections::HashMap::new();

	References.insert(String::from("ITerminalService"), Files);

	let Rows = LibraryStore::Consumer::Derive(&[One], &References);

	assert_eq!(Rows.len(), 2, "the declaring module is not its own consumer");

	assert_eq!(Rows[0].Module, "vs/platform/terminal/node/terminalProcess.ts");

	assert_eq!(Rows[0].Context, "node");

	assert_eq!(
		Rows[0].Service,
		"terminalService@vs/platform/terminal/common/terminal.ts"
	);

	assert_eq!(
		Rows[1].Module,
		"vs/workbench/contrib/terminal/browser/terminalView.ts"
	);

	assert_eq!(Rows[1].Context, "browser/common");
}

#[test]
fn the_consumer_checks_name_an_unknown_service_and_context() {
	let Fixture = Fixture::New("checks");

	let Store = Fixture.Store();

	LibraryStore::Capability::Write(
		&Store,
		&LibraryStore::Capability::Defaults(),
	)
	.expect("writes capabilities");

	LibraryStore::Composition::Write(
		&Store,
		&LibraryStore::Composition::Defaults(),
	)
	.expect("writes compositions");

	LibraryStore::Route::Write(&Store, &LibraryStore::Route::Defaults())
		.expect("writes routes");

	LibraryStore::Selection::Write(
		&Store,
		&LibraryStore::Selection::Defaults(),
	)
	.expect("writes selections");

	let Service = LibraryStore::Service::Type {
		Dependents:1,

		Derivation:String::from("test"),

		ID:String::from("terminalService"),

		Line:Some(10),

		Module:String::from("vs/platform/terminal/common/terminal.ts"),

		Resolution:LibraryStore::Service::Resolution {
			Evidence:String::from("createDecorator('terminalService')"),

			Key:String::from("Id"),

			Mechanism:String::from("createDecorator"),

			Module:String::from(
				"vs/platform/instantiation/common/instantiation.ts",
			),
		},

		Side:String::from("both"),

		SourceSha256:None,

		Symbol:String::from("ITerminalService"),

		Type:String::new(),
	};

	LibraryStore::Service::Write(&Store, &[Service])
		.expect("writes the service");

	LibraryStore::Consumer::Write(
		&Store,
		&[
			Row(
				"terminalService@vs/platform/terminal/common/terminal.ts",
				"ITerminalService",
				"vs/platform/terminal/node/terminalProcess.ts",
				"node",
			),
			Row(
				"missingService@vs/other/thing.ts",
				"IMissing",
				"vs/platform/terminal/node/terminalProcess.ts",
				"node",
			),
			Row(
				"terminalService@vs/platform/terminal/common/terminal.ts",
				"ITerminalService",
				"vs/workbench/contrib/a/browser/a.ts",
				"cosmic",
			),
		],
	)
	.expect("writes the consumers");

	let Diagnostics =
		LibraryStore::Check::Run::Fn(&Store).expect("runs checks");

	let Bad:Vec<&LibraryStore::Check::Diagnostic> = Diagnostics
		.iter()
		.filter(|Each| {
			Each.Check == "Every_Consumer_Names_A_Service"
				|| Each.Check == "Every_Consumer_Names_A_Context"
		})
		.collect();

	assert_eq!(
		Bad.len(),
		2,
		"one unknown service and one unknown context: {Bad:?}"
	);

	assert!(
		Bad.iter().any(|Each| Each.Check == "Every_Consumer_Names_A_Service")
	);

	assert!(
		Bad.iter().any(|Each| Each.Check == "Every_Consumer_Names_A_Context")
	);
}

#[test]
fn the_dependents_count_matches_the_consumer_rows() {
	let Fixture = Fixture::New("dependents");

	let Store = Fixture.Store();

	LibraryStore::Capability::Write(
		&Store,
		&LibraryStore::Capability::Defaults(),
	)
	.expect("writes capabilities");

	LibraryStore::Composition::Write(
		&Store,
		&LibraryStore::Composition::Defaults(),
	)
	.expect("writes compositions");

	LibraryStore::Route::Write(&Store, &LibraryStore::Route::Defaults())
		.expect("writes routes");

	LibraryStore::Selection::Write(
		&Store,
		&LibraryStore::Selection::Defaults(),
	)
	.expect("writes selections");

	let Service = LibraryStore::Service::Type {
		Dependents:2,

		Derivation:String::from("test"),

		ID:String::from("terminalService"),

		Line:Some(10),

		Module:String::from("vs/platform/terminal/common/terminal.ts"),

		Resolution:LibraryStore::Service::Resolution {
			Evidence:String::from("createDecorator('terminalService')"),

			Key:String::from("Id"),

			Mechanism:String::from("createDecorator"),

			Module:String::from(
				"vs/platform/instantiation/common/instantiation.ts",
			),
		},

		Side:String::from("both"),

		SourceSha256:None,

		Symbol:String::from("ITerminalService"),

		Type:String::new(),
	};

	LibraryStore::Service::Write(&Store, &[Service.clone()])
		.expect("writes the service");

	LibraryStore::Consumer::Write(
		&Store,
		&[
			Row(
				"terminalService@vs/platform/terminal/common/terminal.ts",
				"ITerminalService",
				"vs/platform/terminal/node/terminalProcess.ts",
				"node",
			),
			Row(
				"terminalService@vs/platform/terminal/common/terminal.ts",
				"ITerminalService",
				"vs/workbench/contrib/terminal/browser/terminalView.ts",
				"browser/common",
			),
		],
	)
	.expect("writes the consumers");

	let Diagnostics =
		LibraryStore::Check::Run::Fn(&Store).expect("runs checks");

	let Bad:Vec<&LibraryStore::Check::Diagnostic> = Diagnostics
		.iter()
		.filter(|Each| Each.Check == "Service_Dependents_Match_Consumers")
		.collect();

	assert!(Bad.is_empty(), "two consumers match Dependents=2: {Bad:?}");

	let Mutated =
		LibraryStore::Service::Type { Dependents:5, ..Service.clone() };

	LibraryStore::Service::Write(&Store, &[Mutated])
		.expect("writes the service");

	let Diagnostics =
		LibraryStore::Check::Run::Fn(&Store).expect("runs checks");

	let Bad:Vec<&LibraryStore::Check::Diagnostic> = Diagnostics
		.iter()
		.filter(|Each| Each.Check == "Service_Dependents_Match_Consumers")
		.collect();

	assert_eq!(Bad.len(), 1, "Dependents=5 vs 2 consumer rows: {Bad:?}");
}

#[test]
fn write_with_records_the_metadata_and_returns_the_count() {
	let Fixture = Fixture::New("write-with");

	let Store = Fixture.Store();

	let One = Row(
		"terminalService@vs/platform/terminal/common/terminal.ts",
		"ITerminalService",
		"vs/platform/terminal/node/terminalProcess.ts",
		"node",
	);

	let Count = LibraryStore::Consumer::Write_With(
		&Store,
		&[One],
		10,
		1,
		"rest:oxc:createDecorator",
		"consumers",
	)
	.expect("writes consumers with metadata");

	assert_eq!(Count, 1);

	let Rows = LibraryStore::Consumer::Read(&Store).expect("reads consumers");

	assert_eq!(Rows.len(), 1);
}

#[test]
fn keys_collect_includes_consumer_rows() {
	let Fixture = Fixture::New("keys");

	let Store = Fixture.Store();

	let One = Row(
		"terminalService@vs/platform/terminal/common/terminal.ts",
		"ITerminalService",
		"vs/platform/terminal/node/terminalProcess.ts",
		"node",
	);

	LibraryStore::Consumer::Write(&Store, &[One]).expect("writes the consumer");

	let Keys = LibraryStore::Key::Collect(&Store).expect("collects keys");

	let Consumer_Keys:Vec<&LibraryStore::Key::Type> =
		Keys.iter().filter(|Each| Each.Family == "Consumer").collect();

	assert_eq!(
		Consumer_Keys.len(),
		1,
		"one consumer key is collected: {Consumer_Keys:?}"
	);

	assert!(
		Consumer_Keys[0].ID.contains(
			"terminalService@vs/platform/terminal/common/terminal.ts"
		)
	);
}

#[test]
fn context_of_maps_each_process_segment() {
	assert_eq!(
		LibraryStore::Consumer::Context_Of("vs/platform/x/node/y.ts"),
		"node"
	);

	assert_eq!(
		LibraryStore::Consumer::Context_Of("vs/code/electron-main/main.ts"),
		"electron-main"
	);

	assert_eq!(
		LibraryStore::Consumer::Context_Of(
			"vs/code/electron-utility/sharedProcess/sharedProcessMain.ts"
		),
		"electron-utility"
	);

	assert_eq!(
		LibraryStore::Consumer::Context_Of(
			"vs/platform/browserView/electron-browser/x.ts"
		),
		"electron-browser"
	);

	assert_eq!(
		LibraryStore::Consumer::Context_Of(
			"vs/workbench/api/worker/extensionHostWorkerMain.ts"
		),
		"worker"
	);

	assert_eq!(
		LibraryStore::Consumer::Context_Of(
			"vs/workbench/contrib/foo/browser/x.ts"
		),
		"browser/common"
	);
}
