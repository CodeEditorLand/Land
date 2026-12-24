//! # Constructive::Emit::Settle::Table: settled registry tables

// The settled table list: macros and types live in `Registry`; this block
// declares every family once (`Emit_<Family>_Registry`, `Render_*`,
// `Template_*`, and `Registries()`).
Table! {
	(
		Emit_Event_Registry,

		Render_Event,

		Template_Event,

		Lifecycle::Event,

		Event_Registry,

		Event_Template,

		"Events.rs"
	),

	(
		Emit_Condition_Registry,

		Render_Condition,

		Template_Condition,

		Contract::Condition,

		Condition_Registry,

		Condition_Template,

		"Conditions.rs"
	),

	(
		Emit_Mined_Registry,

		Render_Mined,

		Template_Mined,

		Knowledge::Mined,

		Mined_Registry,

		Mined_Template,

		"Mined.rs"
	),

	(
		Emit_Consumer_Registry,

		Render_Consumer,

		Template_Consumer,

		Projection::Consumer,

		Consumer_Registry,

		Consumer_Template,

		"Consumers.rs"
	),

	(
		Emit_Schema_Registry,

		Render_Schema,

		Template_Schema,

		Contract::Schema,

		Schema_Registry,

		Schema_Template,

		"Schemas.rs"
	),

	(
		Emit_Service_Registry,

		Render_Service,

		Template_Service,

		Contract::Service,

		Service_Registry,

		Service_Template,

		"Services.rs"
	),

	(
		Emit_Boundary_Registry,

		Render_Boundary,

		Template_Boundary,

		Interface::Boundary,

		Boundary_Registry,

		Boundary_Template,

		"Boundaries.rs"
	),

	(
		Emit_Channel_Registry,

		Render_Channel,

		Template_Channel,

		Contract::Channel,

		Channel_Registry,

		Channel_Template,

		"Channels.rs"
	),

	(
		Emit_Proxy_Registry,

		Render_Proxy,

		Template_Proxy,

		Contract::Proxy,

		Proxy_Registry,

		Proxy_Template,

		"Proxies.rs"
	),

	(
		Emit_ExtensionPoint_Registry,

		Render_ExtensionPoint,

		Template_ExtensionPoint,

		Interface::ExtensionPoint,

		ExtensionPoint_Registry,

		ExtensionPoint_Template,

		"ExtensionPoints.rs"
	),

	(
		Emit_StateFamily_Registry,

		Render_StateFamily,

		Template_StateFamily,

		Lifecycle::StateFamily,

		StateFamily_Registry,

		StateFamily_Template,

		"StateFamilies.rs"
	),

	(
		Emit_Menu_Registry,

		Render_Menu,

		Template_Menu,

		Inventory::Menu,

		Menu_Registry,

		Menu_Template,

		"Menus.rs"
	),

	(
		Emit_Host_Registry,

		Render_Host,

		Template_Host,

		Interface::Host,

		Host_Registry,

		Host_Template,

		"Hosts.rs"
	),

	(
		Emit_HostEntry_Registry,

		Render_HostEntry,

		Template_HostEntry,

		Interface::Host::Declaration::Entry,

		HostEntry_Registry,

		HostEntry_Template,

		"HostEntries.rs"
	),

	(
		Emit_Capability_Registry,

		Render_Capability,

		Template_Capability,

		Contract::Capability,

		Capability_Registry,

		Capability_Template,

		"Capabilities.rs"
	),

	(
		Emit_Extension_Registry,

		Render_Extension,

		Template_Extension,

		Interface::Extension,

		Extension_Registry,

		Extension_Template,

		"Extensions.rs"
	),

	(
		Emit_Keybinding_Registry,

		Render_Keybinding,

		Template_Keybinding,

		Inventory::Keybinding,

		Keybinding_Registry,

		Keybinding_Template,

		"Keybindings.rs"
	),

	(
		Emit_Requirement_Registry,

		Render_Requirement,

		Template_Requirement,

		Projection::Requirement,

		Requirement_Registry,

		Requirement_Template,

		"Requirement.rs"
	),

	(
		Emit_Hook_Registry,

		Render_Hook,

		Template_Hook,

		Flow::Hook,

		Hook_Registry,

		Hook_Template,

		"Hooks.rs"
	),

	(
		Emit_Composition_Registry,

		Render_Composition,

		Template_Composition,

		Contract::Composition,

		Composition_Registry,

		Composition_Template,

		"Compositions.rs"
	),

	(
		Emit_Selection_Registry,

		Render_Selection,

		Template_Selection,

		Contract::Selection,

		Selection_Registry,

		Selection_Template,

		"Selections.rs"
	),

	(
		Emit_Rail_Registry,

		Render_Rail,

		Template_Rail,

		Flow::Rail,

		Rail_Registry,

		Rail_Template,

		"Rails.rs"
	),

	(
		Emit_Subscription_Registry,

		Render_Subscription,

		Template_Subscription,

		Projection::Subscription,

		Subscription_Registry,

		Subscription_Template,

		"Subscriptions.rs"
	),

	(
		Emit_Connection_Registry,

		Render_Connection,

		Template_Connection,

		Flow::Connection,

		Connection_Registry,

		Connection_Template,

		"Connections.rs"
	),

	(
		Emit_Freeze_Registry,

		Render_Freeze,

		Template_Freeze,

		Build::Freeze,

		Freeze_Registry,

		Freeze_Template,

		"Freezes.rs"
	),

	(
		Emit_Lock_Registry,

		Render_Lock,

		Template_Lock,

		Build::Lock,

		Lock_Registry,

		Lock_Template,

		"Locks.rs"
	),

	(
		Emit_View_Registry,

		Render_View,

		Template_View,

		Projection::View,

		View_Registry,

		View_Template,

		"Views.rs"
	),

	(
		Emit_Concept_Registry,

		Render_Concept,

		Template_Concept,

		Knowledge::Concept,

		Concept_Registry,

		Concept_Template,

		"Concepts.rs"
	),

	(
		Emit_Column_Registry,

		Render_Column,

		Template_Column,

		Projection::Column,

		Column_Registry,

		Column_Template,

		"Columns.rs"
	),

	(
		Emit_Filter_Registry,

		Render_Filter,

		Template_Filter,

		Projection::Filter,

		Filter_Registry,

		Filter_Template,

		"Filters.rs"
	),

	(
		Emit_Listener_Registry,

		Render_Listener,

		Template_Listener,

		Projection::Listener,

		Listener_Registry,

		Listener_Template,

		"Listeners.rs"
	),

	(
		Emit_Index_Registry,

		Render_Index,

		Template_Index,

		Projection::Index,

		Index_Registry,

		Index_Template,

		"Indexes.rs"
	),
}
