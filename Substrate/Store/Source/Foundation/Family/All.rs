//! # LibraryStore::Foundation::Family::All

/// The registry of declared families. A new family is one `Family!`
/// declaration and one line here.
pub fn Fn() -> Vec<Tabular::Record::Descriptor::Struct> {

	vec![
		crate::Foundation::Error::Descriptor(),

		crate::Workflow::Need::Descriptor(),

		crate::Lifecycle::Terminal::Descriptor(),

		crate::Contract::Selection::Descriptor(),

		crate::Contract::Constraint::Descriptor(),

		crate::Contract::Capability::Descriptor(),

		crate::Contract::Composition::Descriptor(),

		crate::Contract::Route::Descriptor(),

		crate::Contract::Feature::Descriptor(),

		crate::Lifecycle::StateFamily::Descriptor(),

		crate::Lifecycle::Event::Descriptor(),

		crate::Lifecycle::State::Descriptor(),

		crate::Lifecycle::Delta::Descriptor(),

		crate::Lifecycle::Position::Descriptor(),

		crate::Runtime::Env::Descriptor(),

		crate::Runtime::Require::Descriptor(),

		crate::Runtime::Policy::Descriptor(),

		crate::Flow::Round::Descriptor(),

		crate::Foundation::Reference::Descriptor(),

		crate::Interface::Extension::Descriptor(),

		crate::Workflow::Workaround::Descriptor(),

		crate::Workflow::Obligation::Descriptor(),

		crate::Workflow::Placement::Descriptor(),

		crate::Interface::ExtensionPoint::Descriptor(),

		crate::Inventory::Keybinding::Descriptor(),

		crate::Inventory::Menu::Descriptor(),

		crate::Interface::Boundary::Descriptor(),

		crate::Workflow::Decision::Descriptor(),

		crate::Interface::Substitution::Descriptor(),

		crate::Workflow::Port::Descriptor(),

		crate::Workflow::Step::Descriptor(),

		crate::Knowledge::Tree::Descriptor(),

		crate::Knowledge::Adapter::Descriptor(),

		crate::Knowledge::Candidate::Descriptor(),

		crate::Knowledge::Tool::Descriptor(),

		crate::Knowledge::Session::Descriptor(),

		crate::Knowledge::Turn::Descriptor(),

		crate::Knowledge::FactKind::Descriptor(),

		crate::Knowledge::Mined::Descriptor(),

		crate::Interface::Host::Descriptor(),

		crate::Interface::Host::Declaration::Entry::Descriptor(),

		crate::Flow::Hook::Descriptor(),

		crate::Flow::Schedule::Descriptor(),

		crate::Flow::Connection::Descriptor(),

		crate::Flow::Commitlog::Descriptor(),

		crate::Build::Freeze::Descriptor(),

		crate::Build::Lock::Descriptor(),

		crate::Projection::View::Descriptor(),

		crate::Knowledge::ProducedBy::Descriptor(),

		crate::Knowledge::Concept::Descriptor(),

		crate::Projection::Column::Descriptor(),

		crate::Projection::Filter::Descriptor(),

		crate::Projection::Listener::Descriptor(),

		crate::Projection::Index::Descriptor(),

		crate::Projection::Consumer::Descriptor(),

		crate::Inventory::Mechanism::Descriptor(),

		crate::Inventory::Surface::Descriptor(),

		crate::Projection::Rule::Descriptor(),

		crate::Projection::Probe::Descriptor(),

		crate::Interface::Host::Declaration::Contract::Descriptor(),

		crate::Interface::Host::Dispersion::Provider::Descriptor(),

		crate::Interface::Host::Dispersion::Override::Descriptor(),

		crate::Interface::Host::Dispersion::Substitution::Descriptor(),

		crate::Interface::Export::Descriptor(),

		crate::Interface::Dialect::Descriptor(),

		crate::Interface::Proposal::Descriptor(),

		crate::Interface::Reading::Descriptor(),

		crate::Inventory::Provider::Descriptor(),

		crate::Lifecycle::Transition::Descriptor(),

		crate::Lifecycle::ControlFlow::Descriptor(),

		crate::Lifecycle::FlowProjection::Descriptor(),

		crate::Inventory::S2::Family::Cell::Descriptor(),

		crate::Inventory::S2::Family::Shape::Descriptor(),

		crate::Inventory::S2::Family::Invocation::Descriptor(),

		crate::Inventory::S2::Family::Sequence::Descriptor(),

		crate::Inventory::S2::Family::Flow::Descriptor(),

		crate::Inventory::S2::Family::Link::Descriptor(),

		crate::Interface::Host::Declaration::Template::Descriptor(),

		crate::Inventory::S2::Family::Policy::Descriptor(),

		crate::Knowledge::Change::Descriptor(),

		crate::Contract::Channel::Descriptor(),

		crate::Build::Check::Descriptor(),

		crate::Contract::Command::Descriptor(),

		crate::Contract::Condition::Descriptor(),

		crate::Inventory::Key::Descriptor(),

		crate::Lifecycle::Machine::Descriptor(),

		crate::Build::Manifest::Descriptor(),

		crate::Build::Plan::Descriptor(),

		crate::Contract::Proxy::Descriptor(),

		crate::Flow::Rail::Descriptor(),

		crate::Workflow::Receipt::Descriptor(),

		crate::Flow::Reducer::Descriptor(),

		crate::Flow::Reduction::Descriptor(),

		crate::Projection::Requirement::Descriptor(),

		crate::Contract::Schema::Descriptor(),

		crate::Contract::Service::Descriptor(),

		crate::Projection::Subscription::Descriptor(),
	]
}

use super::*;
