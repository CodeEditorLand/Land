//! # Tabular::Test::Table::Every_Table_Is_Typed_Named_And_Unique: every table is typed named and unique

macro_rules! Table_Pairs {

	($(($Name:ident, $Table:expr)),* $(,)?) => {
		vec![$( (stringify!($Name), $Table) ),*]
	};
}

#[test]
fn Fn() {
	let Tables: Vec<(
		&str,
		redb::TableDefinition<'static, &'static str, &'static [u8]>,
	)> = Table_Pairs![
		(
			Metadata,

			Tabular::Storage::Table::Foundation::Identity::Metadata::Const
		),

		(
			CacheFactScan,

			Tabular::Storage::Table::Cache::FactScan::Const
		),

		(Source, Tabular::Storage::Table::Structure::Record::Source::Const),

		(
			Operation,

			Tabular::Storage::Table::Structure::Record::Operation::Const
		),

		(Route, Tabular::Storage::Table::Structure::Record::Route::Const),

		(
			Obligation,

			Tabular::Storage::Table::Structure::Record::Obligation::Const
		),

		(Receipt, Tabular::Storage::Table::Structure::Record::Receipt::Const),

		(Claim, Tabular::Storage::Table::Structure::Record::Claim::Const),

		(Artefact, Tabular::Storage::Table::Structure::Record::Artefact::Const),

		(Clock, Tabular::Storage::Table::Foundation::Identity::Clock::Const),

		(Plan, Tabular::Storage::Table::Structure::Flow::Plan::Const),

		(Machine, Tabular::Storage::Table::Structure::Flow::Machine::Const),

		(Rail, Tabular::Storage::Table::Structure::Flow::Rail::Const),

		(Touch, Tabular::Storage::Table::Structure::Flow::Touch::Const),

		(
			Subscription,

			Tabular::Storage::Table::Structure::Flow::Subscription::Const
		),

		(
			Constraint,

			Tabular::Storage::Table::Structure::Flow::Constraint::Const
		),

		(Selection, Tabular::Storage::Table::Structure::Flow::Selection::Const),

		(Reduction, Tabular::Storage::Table::Structure::Flow::Reduction::Const),

		(Error, Tabular::Storage::Table::Structure::Fault::Error::Const),

		(Terminal, Tabular::Storage::Table::Structure::Fault::Terminal::Const),

		(Need, Tabular::Storage::Table::Structure::Fault::Need::Const),

		(Key, Tabular::Storage::Table::Structure::Fault::Key::Const),

		(Check, Tabular::Storage::Table::Structure::Fault::Check::Const),

		(
			Diagnostic,

			Tabular::Storage::Table::Structure::Fault::Diagnostic::Const
		),

		(
			Reducer,

			Tabular::Storage::Table::Contract::Capability::Reducer::Const
		),

		(
			Feature,

			Tabular::Storage::Table::Contract::Capability::Feature::Const
		),

		(
			Capability,

			Tabular::Storage::Table::Contract::Capability::Capability::Const
		),

		(Tree, Tabular::Storage::Table::Contract::Capability::Tree::Const),

		(
			Adapter,

			Tabular::Storage::Table::Contract::Capability::Adapter::Const
		),

		(
			Candidate,

			Tabular::Storage::Table::Contract::Capability::Candidate::Const
		),

		(Tool, Tabular::Storage::Table::Contract::Capability::Tool::Const),

		(Session, Tabular::Storage::Table::Contract::Fact::Session::Const),

		(Turn, Tabular::Storage::Table::Contract::Fact::Turn::Const),

		(FactKind, Tabular::Storage::Table::Contract::Fact::FactKind::Const),

		(Mined, Tabular::Storage::Table::Contract::Fact::Mined::Const),

		(Port, Tabular::Storage::Table::Contract::Fact::Port::Const),

		(Step, Tabular::Storage::Table::Contract::Fact::Step::Const),

		(
			Composition,

			Tabular::Storage::Table::Contract::Fact::Composition::Const
		),

		(Manifest, Tabular::Storage::Table::Contract::Fact::Manifest::Const),

		(Command, Tabular::Storage::Table::Contract::Command::Command::Const),

		(Change, Tabular::Storage::Table::Contract::Command::Change::Const),

		(
			Condition,

			Tabular::Storage::Table::Contract::Command::Condition::Const
		),

		(Proxy, Tabular::Storage::Table::Contract::Command::Proxy::Const),

		(Schema, Tabular::Storage::Table::Contract::Service::Schema::Const),

		(
			Requirement,

			Tabular::Storage::Table::Contract::Service::Requirement::Const
		),

		(Channel, Tabular::Storage::Table::Contract::Service::Channel::Const),

		(Consumer, Tabular::Storage::Table::Contract::Service::Consumer::Const),

		(Service, Tabular::Storage::Table::Contract::Service::Service::Const),

		(
			StateFamily,

			Tabular::Storage::Table::Model::State::StateFamily::Const
		),

		(Event, Tabular::Storage::Table::Model::State::Event::Const),

		(State, Tabular::Storage::Table::Model::State::State::Const),

		(Delta, Tabular::Storage::Table::Model::State::Delta::Const),

		(Position, Tabular::Storage::Table::Model::State::Position::Const),

		(Env, Tabular::Storage::Table::Foundation::Runtime::Env::Const),

		(Round, Tabular::Storage::Table::Foundation::Runtime::Round::Const),

		(Reference, Tabular::Storage::Table::Model::State::Reference::Const),

		(Decision, Tabular::Storage::Table::Model::State::Decision::Const),

		(
			Substitution,

			Tabular::Storage::Table::Model::State::Substitution::Const
		),

		(Boundary, Tabular::Storage::Table::Model::Boundary::Boundary::Const),

		(
			ExtensionPoint,

			Tabular::Storage::Table::Model::Boundary::ExtensionPoint::Const
		),

		(Hook, Tabular::Storage::Table::Model::Boundary::Hook::Const),

		(Schedule, Tabular::Storage::Table::Model::Boundary::Schedule::Const),

		(
			Connection,

			Tabular::Storage::Table::Model::Boundary::Connection::Const
		),

		(
			Commitlog,

			Tabular::Storage::Table::Foundation::Store::Commitlog::Const
		),

		(Freeze, Tabular::Storage::Table::Foundation::Store::Freeze::Const),

		(Lock, Tabular::Storage::Table::Foundation::Store::Lock::Const),

		(View, Tabular::Storage::Table::Foundation::Store::View::Const),

		(
			Produced_By,

			Tabular::Storage::Table::Foundation::Store::Produced_By::Const
		),

		(
			Generation,

			Tabular::Storage::Table::Foundation::Store::Generation::Const
		),

		(Concept, Tabular::Storage::Table::Model::Schema::Concept::Const),

		(Column, Tabular::Storage::Table::Model::Schema::Column::Const),

		(Filter, Tabular::Storage::Table::Model::Schema::Filter::Const),

		(Listener, Tabular::Storage::Table::Model::Schema::Listener::Const),

		(Index, Tabular::Storage::Table::Model::Schema::Index::Const),

		(Workaround, Tabular::Storage::Table::Model::Policy::Workaround::Const),

		(Placement, Tabular::Storage::Table::Model::Policy::Placement::Const),

		(Extension, Tabular::Storage::Table::Model::Policy::Extension::Const),

		(Keybinding, Tabular::Storage::Table::Model::Policy::Keybinding::Const),

		(Menu, Tabular::Storage::Table::Model::Policy::Menu::Const),

		(Require, Tabular::Storage::Table::Model::Policy::Require::Const),

		(Policy, Tabular::Storage::Table::Model::Policy::Policy::Const),

		(Host, Tabular::Storage::Table::Host::Adapter::Host::Const),

		(Host_Entry, Tabular::Storage::Table::Host::Adapter::Host_Entry::Const),

		(Mechanism, Tabular::Storage::Table::Host::Surface::Mechanism::Const),

		(Surface, Tabular::Storage::Table::Host::Surface::Surface::Const),

		(Rule, Tabular::Storage::Table::Host::Surface::Rule::Const),

		(Probe, Tabular::Storage::Table::Host::Surface::Probe::Const),

		(
			Host_Contract,

			Tabular::Storage::Table::Host::Adapter::Host_Contract::Const
		),

		(
			Host_Provider,

			Tabular::Storage::Table::Host::Adapter::Host_Provider::Const
		),

		(
			Host_Override,

			Tabular::Storage::Table::Host::Adapter::Host_Override::Const
		),

		(
			Host_Substitution,

			Tabular::Storage::Table::Host::Adapter::Host_Substitution::Const
		),

		(Export, Tabular::Storage::Table::Host::Surface::Export::Const),

		(Dialect, Tabular::Storage::Table::Host::Surface::Dialect::Const),

		(Proposal, Tabular::Storage::Table::Host::Surface::Proposal::Const),

		(Reading, Tabular::Storage::Table::Host::Surface::Reading::Const),

		(
			HostTemplate,

			Tabular::Storage::Table::Host::Adapter::HostTemplate::Const
		),

		(S2Policy, Tabular::Storage::Table::S2::Cell::S2Policy::Const),

		(Provider, Tabular::Storage::Table::S2::Flow::Provider::Const),

		(Transition, Tabular::Storage::Table::S2::Flow::Transition::Const),

		(ControlFlow, Tabular::Storage::Table::S2::Flow::ControlFlow::Const),

		(
			FlowProjection,

			Tabular::Storage::Table::S2::Flow::FlowProjection::Const
		),

		(S2Cell, Tabular::Storage::Table::S2::Cell::S2Cell::Const),

		(S2Shape, Tabular::Storage::Table::S2::Cell::S2Shape::Const),

		(S2Invocation, Tabular::Storage::Table::S2::Cell::S2Invocation::Const),

		(S2Sequence, Tabular::Storage::Table::S2::Cell::S2Sequence::Const),

		(S2Flow, Tabular::Storage::Table::S2::Cell::S2Flow::Const),

		(S2Link, Tabular::Storage::Table::S2::Cell::S2Link::Const),

		(
			DerivedDecisionPolicy,

			Tabular::Storage::Table::Derived::DecisionPolicy::Const
		),

		(
			DerivedStateAuthority,

			Tabular::Storage::Table::Derived::StateAuthority::Const
		),

		(
			DerivedCrossLanguage,

			Tabular::Storage::Table::Derived::CrossLanguage::Const
		),

		(
			DerivedMainThreadProtocol,

			Tabular::Storage::Table::Derived::MainThreadProtocol::Const
		),

		(
			DerivedConfigurationModel,

			Tabular::Storage::Table::Derived::ConfigurationModel::Const
		),

		(
			DerivedFeatureGraph,

			Tabular::Storage::Table::Derived::FeatureGraph::Const
		),

		(
			DerivedKnowledgeDCEPlan,

			Tabular::Storage::Table::Derived::KnowledgeDCEPlan::Const
		),

		(
			DerivedKnowledgeDCEState,

			Tabular::Storage::Table::Derived::KnowledgeDCEState::Const
		),

		(
			DerivedContributionGraphReport,

			Tabular::Storage::Table::Derived::ContributionGraphReport::Const
		),

		(
			DerivedProvenanceLedger,

			Tabular::Storage::Table::Derived::ProvenanceLedger::Const
		),

		(
			DerivedIdentifierVocabulary,

			Tabular::Storage::Table::Derived::IdentifierVocabulary::Const
		),

		(
			DerivedContributionRegistry,

			Tabular::Storage::Table::Derived::ContributionRegistry::Const
		),

		(
			DerivedImplementationState,

			Tabular::Storage::Table::Derived::ImplementationState::Const
		),

		(
			DerivedReactorConformanceCertificate,

			Tabular::Storage::Table::Derived::ReactorConformanceCertificate::Const
		),

		(
			DerivedGenerationRegistry,

			Tabular::Storage::Table::Derived::GenerationRegistry::Const
		),

		(
			DerivedProtocol,

			Tabular::Storage::Table::Derived::Protocol::Const
		),

		(
			UpstreamConstant,

			Tabular::Storage::Table::Upstream::Constant::Const
		),

		(
			UpstreamEffectClaim,

			Tabular::Storage::Table::Upstream::EffectClaim::Const
		),

		(
			UpstreamEffectClaimSnapshot,

			Tabular::Storage::Table::Upstream::EffectClaimSnapshot::Const
		),

		(
			UpstreamLifecyclePhase,

			Tabular::Storage::Table::Upstream::LifecyclePhase::Const
		),

		(
			UpstreamPackageReach,

			Tabular::Storage::Table::Upstream::PackageReach::Const
		),

		(
			UpstreamPromptLocation,

			Tabular::Storage::Table::Upstream::PromptLocation::Const
		),

		(
			UpstreamRouteShell,

			Tabular::Storage::Table::Upstream::RouteShell::Const
		),

		(
			UpstreamTauriConfig,

			Tabular::Storage::Table::Upstream::TauriConfig::Const
		),

		(
			UpstreamContributionExtension,

			Tabular::Storage::Table::Upstream::ContributionExtension::Const
		),

		(
			UpstreamContributionLanguage,

			Tabular::Storage::Table::Upstream::ContributionLanguage::Const
		),

		(
			UpstreamContributionConfigurationKey,

			Tabular::Storage::Table::Upstream::ContributionConfigurationKey::Const
		),

		(
			UpstreamContributionView,

			Tabular::Storage::Table::Upstream::ContributionView::Const
		),

		(
			UpstreamContributionViewContainer,

			Tabular::Storage::Table::Upstream::ContributionViewContainer::Const
		),

		(
			UpstreamContributionContextKey,

			Tabular::Storage::Table::Upstream::ContributionContextKey::Const
		),

		(
			UpstreamContributionAPIProposal,

			Tabular::Storage::Table::Upstream::ContributionAPIProposal::Const
		),

		(
			UpstreamContributionWorkbenchModule,

			Tabular::Storage::Table::Upstream::ContributionWorkbenchModule::Const
		),

		(
			UpstreamContributionMeta,

			Tabular::Storage::Table::Upstream::ContributionMeta::Const
		),

		(
			UpstreamFactScan,

			Tabular::Storage::Table::Upstream::FactScan::Const
		),

		(
			UpstreamFactSnapshot,

			Tabular::Storage::Table::Upstream::FactSnapshot::Const
		),

		(
			UpstreamVSCodeAPI,

			Tabular::Storage::Table::Upstream::VSCodeAPI::Const
		),

		(
			UpstreamVSCodeDTS,

			Tabular::Storage::Table::Upstream::VSCodeDTS::Const
		),

		(
			UpstreamVSCodeDTSSurface,

			Tabular::Storage::Table::Upstream::VSCodeDTSSurface::Const
		),

		(
			UpstreamVSCodeProtocolAlias,

			Tabular::Storage::Table::Upstream::VSCodeProtocolAlias::Const
		),

		(
			UpstreamVSCodeProtocolChannel,

			Tabular::Storage::Table::Upstream::VSCodeProtocolChannel::Const
		),

		(
			UpstreamVSCodeProtocolInventory,

			Tabular::Storage::Table::Upstream::VSCodeProtocolInventory::Const
		),

		(
			UpstreamVSCodeProtocolMethod,

			Tabular::Storage::Table::Upstream::VSCodeProtocolMethod::Const
		),

		(
			UpstreamVSCodeProtocolProxy,

			Tabular::Storage::Table::Upstream::VSCodeProtocolProxy::Const
		),

		(
			UpstreamVSCodeProtocolProxyOrder,

			Tabular::Storage::Table::Upstream::VSCodeProtocolProxyOrder::Const
		),

		(
			UpstreamVSCodeProtocolShape,

			Tabular::Storage::Table::Upstream::VSCodeProtocolShape::Const
		),

		(
			UpstreamVSCodeSchemaAPI,

			Tabular::Storage::Table::Upstream::VSCodeSchemaAPI::Const
		),

		(
			UpstreamVSCodeSchemaInterface,

			Tabular::Storage::Table::Upstream::VSCodeSchemaInterface::Const
		),

		(
			UpstreamVSCodeSchemaMeta,

			Tabular::Storage::Table::Upstream::VSCodeSchemaMeta::Const
		),

		(
			UpstreamVSCodeSchemaMethod,

			Tabular::Storage::Table::Upstream::VSCodeSchemaMethod::Const
		),

		(
			UpstreamVSCodeSchemaType,

			Tabular::Storage::Table::Upstream::VSCodeSchemaType::Const
		),

		(
			UpstreamVSCodeType,

			Tabular::Storage::Table::Upstream::VSCodeType::Const
		),

		(
			DerivedContainer,

			Tabular::Storage::Table::Derived::Container::Const
		),

		(
			KnowledgeContainer,

			Tabular::Storage::Table::Knowledge::Container::Const
		),

		(
			KnowledgeContainerChannel,

			Tabular::Storage::Table::Knowledge::ContainerChannel::Const
		),

		(
			KnowledgeContainerRoute,

			Tabular::Storage::Table::Knowledge::ContainerRoute::Const
		),

		(
			KnowledgeContainerDelivery,

			Tabular::Storage::Table::Knowledge::ContainerDelivery::Const
		),

		(
			KnowledgeContainerFacet,

			Tabular::Storage::Table::Knowledge::ContainerFacet::Const
		),

		(
			KnowledgeContainerPlaceholder,

			Tabular::Storage::Table::Knowledge::ContainerPlaceholder::Const
		),

		(
			KnowledgeContainerMeasurement,

			Tabular::Storage::Table::Knowledge::ContainerMeasurement::Const
		),

		(
			DerivedSelfSolutionCertificate,

			Tabular::Storage::Table::Derived::SelfSolutionCertificate::Const
		),

		(
			DerivedAlembicFlow,

			Tabular::Storage::Table::Derived::AlembicFlow::Const
		),

		(
			DerivedAlembicBenchmarkReport,

			Tabular::Storage::Table::Derived::AlembicBenchmarkReport::Const
		),

		(
			DerivedSourceInventory,

			Tabular::Storage::Table::Derived::SourceInventory::Const
		),
	];

	let mut Seen = BBTreeSet::new();

	for (Expected, Table) in Tables {
		let Name = Table.name();

		assert_eq!(Name, Expected);

		assert!(!Name.is_empty());

		assert!(Seen.insert(Name.to_string()), "duplicate table name {Name}");
	}
}

use bbtree::unsync::BBTreeSet;
use redb::TableHandle;
use Tabular::Storage::Table;
