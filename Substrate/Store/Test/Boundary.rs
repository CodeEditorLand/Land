//! # LibraryStore::Test::Boundary: boundary projection keyed by service row
//!
//! ## Contract
//!
//! - `Boundary::Derive(<Store>) -> Result` MUST produce one boundary per
//!   `Service` row, keyed `<ServiceID>@<Module>`, so two rows sharing an id in
//!   different modules MUST remain distinct.
//! - `Boundary::Write(<Store>, <Rows>)` MUST persist the derived rows, and
//!   `LibraryStore::Check::Run::Fn` MUST report no `Boundary_Matches_Derive` or
//!   `Every_Boundary_Names_A_Service` diagnostics (mechanism: `Result` and
//!   check list).
//! - A service symbol `I<Class>` MUST attach the `<Module>#<Class>` schema to
//!   its boundary.
//! - A service whose decorator type argument names an interface MUST attach
//!   that interface's schema instead.
//!
//! ## Limits
//!
//! - Uses scratch stores and a fixed set of capabilities, compositions, routes
//!   and selections; it does not cover other schema kinds.
//! - Removes the scratch file at the end of each test; a panic leaves it
//!   behind.
//!
//! Because: the bare service id collides across modules, so the row key must
//! include the module.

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

/// One service row: the same id and symbol, declared in a given module.
fn Row(ID:&str, Symbol:&str, Module:&str) -> LibraryStore::Service::Type {
	LibraryStore::Service::Type {
		Dependents:0,

		Derivation:String::from("test"),

		ID:String::from(ID),

		Line:Some(1),

		Module:String::from(Module),

		Resolution:LibraryStore::Service::Resolution {
			Evidence:String::from("createDecorator('...')"),

			Key:String::from("Id"),

			Mechanism:String::from("createDecorator"),

			Module:String::from(
				"vs/platform/instantiation/common/instantiation.ts",
			),
		},

		Side:String::from("both"),

		SourceSha256:None,

		Symbol:String::from(Symbol),

		Type:String::new(),
	}
}

#[test]
fn two_service_rows_sharing_an_id_derive_two_boundaries() {
	let Fixture = Fixture::New("key");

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

	let First = "vs/editor/browser/services/codeEditorService.ts";

	let Second = "vs/workbench/contrib/codeEditor/browser/x.ts";

	LibraryStore::Service::Write(
		&Store,
		&[
			Row("IEditorCancelService", "IEditorCancelService", First),
			Row("IEditorCancelService", "IEditorCancelService", Second),
		],
	)
	.expect("writes services");

	let Derived =
		LibraryStore::Boundary::Derive(&Store).expect("derives boundaries");

	assert_eq!(Derived.len(), 2, "one boundary per service row");

	let Keys:bbtree::unsync::BBTreeSet<String> =
		Derived.iter().map(|Each| Each.Service.clone()).collect();

	assert_eq!(
		Keys.len(),
		2,
		"the boundary service keys are distinct: {Keys:?}"
	);

	assert!(
		Keys.contains(&format!("IEditorCancelService@{First}")),
		"the first row key is a boundary: {Keys:?}"
	);

	assert!(
		Keys.contains(&format!("IEditorCancelService@{Second}")),
		"the second row key is a boundary: {Keys:?}"
	);

	LibraryStore::Boundary::Write(&Store, &Derived).expect("writes boundaries");

	let Diagnostics =
		LibraryStore::Check::Run::Fn(&Store).expect("runs checks");

	let Bad:Vec<&LibraryStore::Check::Diagnostic> = Diagnostics
		.iter()
		.filter(|Each| {
			Each.Check == "Boundary_Matches_Derive"
				|| Each.Check == "Every_Boundary_Names_A_Service"
		})
		.collect();

	assert!(Bad.is_empty(), "boundary checks must pass: {Bad:?}");
}

#[test]
fn boundary_attaches_the_class_schema_of_a_decorator_typed_service() {
	let Fixture = Fixture::New("symbol");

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

	let Module = "vs/platform/agentHost/node/agentHostStateManager.ts";

	LibraryStore::Service::Write(
		&Store,
		&[Row("agentHostStateManager", "IAgentHostStateManager", Module)],
	)
	.expect("writes services");

	LibraryStore::Schema::Write(
		&Store,
		&[LibraryStore::Schema::Type {
			Derivation:String::from("test"),

			Extends:Vec::new(),

			Holes:Vec::new(),

			ID:format!("{Module}#AgentHostStateManager"),

			Kind:String::from("class"),

			Line:Some(375),

			Members:Vec::new(),

			Module:String::from(Module),

			Name:String::from("AgentHostStateManager"),

			Side:String::from("node"),

			SourceSha256:None,
		}],
	)
	.expect("writes schemas");

	let Derived =
		LibraryStore::Boundary::Derive(&Store).expect("derives boundaries");

	let Boundary = Derived
		.iter()
		.find(|Each| Each.Service == format!("agentHostStateManager@{Module}"))
		.expect("the service has a boundary");

	assert_eq!(
		Boundary.Schemas,
		vec![format!("{Module}#AgentHostStateManager")],
		"a service whose symbol is `I<Class>` attaches the `<Class>` schema"
	);

	// A decorator whose type argument names another interface attaches that
	// interface's schema too.
	let Other = "vs/platform/customizationMarketplace/common/\
	             platformCustomizationMarketplaceService.ts";

	let mut Decorator = Row(
		"platformCustomizationMarketplaceService",
		"IPlatformCustomizationMarketplaceService",
		Other,
	);

	Decorator.Type = String::from("ICustomizationMarketplaceService");

	LibraryStore::Service::Write(&Store, &[Decorator])
		.expect("writes the service");

	LibraryStore::Schema::Write(
		&Store,
		&[LibraryStore::Schema::Type {
			Derivation:String::from("test"),

			Extends:Vec::new(),

			Holes:Vec::new(),

			ID:format!("{Other}#ICustomizationMarketplaceService"),

			Kind:String::from("interface"),

			Line:Some(1),

			Members:Vec::new(),

			Module:String::from(
				"vs/platform/customizationMarketplace/common/\
				 customizationMarketplaceService.ts",
			),

			Name:String::from("ICustomizationMarketplaceService"),

			Side:String::from("both"),

			SourceSha256:None,
		}],
	)
	.expect("writes the schema");

	let Derived =
		LibraryStore::Boundary::Derive(&Store).expect("derives boundaries");

	let Typed = Derived
		.iter()
		.find(|Each| {
			Each.Service
				== format!("platformCustomizationMarketplaceService@{Other}")
		})
		.expect("the decorator-typed service has a boundary");

	assert_eq!(
		Typed.Schemas,
		vec![format!("{Other}#ICustomizationMarketplaceService")],
		"a service whose decorator type argument names an interface attaches \
		 its schema"
	);
}
