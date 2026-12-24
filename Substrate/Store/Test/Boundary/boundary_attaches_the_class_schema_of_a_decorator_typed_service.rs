//! # LibraryStore::Test::Boundary::boundary_attaches_the_class_schema_of_a_decorator_typed_service: boundary attaches the class schema of a decorator typed service
//!
//! ## Contract
//!
//! - `Fn` pins the `boundary_attaches_the_class_schema_of_a_decorator_typed_service` case as authored.

#[test]
fn Fn() {
	let Fixture = Fixture::New("symbol");

	let Store = Fixture.Store();

	LibraryStore::Contract::Capability::Write(
		&Store,
		&LibraryStore::Contract::Capability::Defaults(),
	)
	.expect("writes capabilities");

	LibraryStore::Contract::Composition::Write(
		&Store,
		&LibraryStore::Contract::Composition::Defaults(),
	)
	.expect("writes compositions");

	LibraryStore::Contract::Route::Write(&Store, &LibraryStore::Contract::Route::Defaults())
		.expect("writes routes");

	LibraryStore::Contract::Selection::Write(
		&Store,
		&LibraryStore::Contract::Selection::Defaults(),
	)
	.expect("writes selections");

	let Module = "vs/platform/agentHost/node/agentHostStateManager.ts";

	LibraryStore::Contract::Service::Write(
		&Store,
		&[Row("agentHostStateManager", "IAgentHostStateManager", Module)],
	)
	.expect("writes services");

	LibraryStore::Contract::Schema::Write(
		&Store,
		&[LibraryStore::Contract::Schema::Type {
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
		LibraryStore::Interface::Boundary::Derive(&Store).expect("derives boundaries");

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

	LibraryStore::Contract::Service::Write(&Store, &[Decorator])
		.expect("writes the service");

	LibraryStore::Contract::Schema::Write(
		&Store,
		&[LibraryStore::Contract::Schema::Type {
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
		LibraryStore::Interface::Boundary::Derive(&Store).expect("derives boundaries");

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

use crate::Support::Shared::Fixture::Struct as Fixture;
use crate::Support::Interface::Boundary::Row::Fn as Row;
