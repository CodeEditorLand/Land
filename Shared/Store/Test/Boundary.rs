//! The boundary projection: one row per service row, keyed by the service
//! row's key.
//!
//! Two declaration sites of one service id in different modules are two
//! `Service` rows; the `Boundary` projection must keep them apart instead of
//! colliding on the bare id.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals
)]

use std::path::PathBuf;

/// A scratch store, removed when the test ends.
struct Fixture {
	Root:PathBuf,
}

impl Fixture {
	fn New(Name:&str) -> Self {
		let Root = std::env::temp_dir()
			.join(format!("store-boundary-{Name}-{}", std::process::id()));

		let _ = std::fs::remove_dir_all(&Root);

		std::fs::create_dir_all(&Root).expect("scratch directory");

		Self { Root }
	}

	fn Store(&self) -> PathBuf { self.Root.join("Knowledge.redb") }
}

impl Drop for Fixture {
	fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.Root); }
}

/// One service row: the same id and symbol, declared in a given module.
fn Row(Id:&str, Symbol:&str, Module:&str) -> Store::Service::Type {
	Store::Service::Type {
		Id:String::from(Id),

		Symbol:String::from(Symbol),

		Type:String::new(),

		Module:String::from(Module),

		Line:Some(1),

		SourceSha256:None,

		Side:String::from("both"),

		Dependents:0,

		Resolution:Store::Service::Resolution {
			Mechanism:String::from("createDecorator"),

			Module:String::from(
				"vs/platform/instantiation/common/instantiation.ts",
			),

			Key:String::from("Id"),

			Evidence:String::from("createDecorator('...')"),
		},

		Derivation:String::from("test"),
	}
}

#[test]
fn two_service_rows_sharing_an_id_derive_two_boundaries() {
	let Fixture = Fixture::New("key");

	let Store = Fixture.Store();

	Store::Capability::Write(&Store, &Store::Capability::Defaults())
		.expect("writes capabilities");

	Store::Composition::Write(&Store, &Store::Composition::Defaults())
		.expect("writes compositions");

	Store::Route::Write(&Store, &Store::Route::Defaults())
		.expect("writes routes");

	Store::Selection::Write(&Store, &Store::Selection::Defaults())
		.expect("writes selections");

	let First = "vs/editor/browser/services/codeEditorService.ts";

	let Second = "vs/workbench/contrib/codeEditor/browser/x.ts";

	Store::Service::Write(
		&Store,
		&[
			Row("IEditorCancelService", "IEditorCancelService", First),
			Row("IEditorCancelService", "IEditorCancelService", Second),
		],
	)
	.expect("writes services");

	let Derived = Store::Boundary::Derive(&Store).expect("derives boundaries");

	assert_eq!(Derived.len(), 2, "one boundary per service row");

	let Keys:std::collections::BTreeSet<String> =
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

	Store::Boundary::Write(&Store, &Derived).expect("writes boundaries");

	let Diagnostics = Store::Check::Run(&Store).expect("runs checks");

	let Bad:Vec<&Store::Check::Diagnostic> = Diagnostics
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

	Store::Capability::Write(&Store, &Store::Capability::Defaults())
		.expect("writes capabilities");

	Store::Composition::Write(&Store, &Store::Composition::Defaults())
		.expect("writes compositions");

	Store::Route::Write(&Store, &Store::Route::Defaults())
		.expect("writes routes");

	Store::Selection::Write(&Store, &Store::Selection::Defaults())
		.expect("writes selections");

	let Module = "vs/platform/agentHost/node/agentHostStateManager.ts";

	Store::Service::Write(
		&Store,
		&[Row("agentHostStateManager", "IAgentHostStateManager", Module)],
	)
	.expect("writes services");

	Store::Schema::Write(
		&Store,
		&[Store::Schema::Type {
			Id:format!("{Module}#AgentHostStateManager"),

			Kind:String::from("class"),

			Name:String::from("AgentHostStateManager"),

			Module:String::from(Module),

			Line:Some(375),

			SourceSha256:None,

			Side:String::from("node"),

			Extends:Vec::new(),

			Members:Vec::new(),

			Holes:Vec::new(),

			Derivation:String::from("test"),
		}],
	)
	.expect("writes schemas");

	let Derived = Store::Boundary::Derive(&Store).expect("derives boundaries");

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

	Store::Service::Write(&Store, &[Decorator]).expect("writes the service");

	Store::Schema::Write(
		&Store,
		&[Store::Schema::Type {
			Id:format!("{Other}#ICustomizationMarketplaceService"),

			Kind:String::from("interface"),

			Name:String::from("ICustomizationMarketplaceService"),

			Module:String::from(
				"vs/platform/customizationMarketplace/common/\
				 customizationMarketplaceService.ts",
			),

			Line:Some(1),

			SourceSha256:None,

			Side:String::from("both"),

			Extends:Vec::new(),

			Members:Vec::new(),

			Holes:Vec::new(),

			Derivation:String::from("test"),
		}],
	)
	.expect("writes the schema");

	let Derived = Store::Boundary::Derive(&Store).expect("derives boundaries");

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
