//! # Tabular::Table: the closed set of record tables
//!
//! ## Contract
//!
//! - Every table MUST be a `const TableDefinition<'static, &'static str,
//!   &'static [u8]>`; names are compile-time constants.
//! - Values MUST be canonical JSON bytes; keys MUST be the semantic identity
//!   string.
//! - Adding or renaming a table MUST be treated as a migration of the stored
//!   format.
//!
//! ## Limits
//!
//! - Table definitions only; readers/writers and family schemas stay in their
//!   owners.
//! - No runtime table construction and no second value encoding.

use redb::TableDefinition;

/// The key a single-projection database's own metadata record is stored under.
///
/// A reader must find the metadata before it knows anything else about the
/// file, so the key cannot be derived from the record it names.
pub const MetadataKey:&str = "Metadata";

/// The metadata key for one projection, so two projections in one store do not
/// overwrite each other's schema, scope and coverage.
pub fn Metadata_For(Projection:&str) -> String {
	format!("Metadata/{Projection}")
}

/// The database's own identity: schema, scope, derivation and projection.
pub const Metadata:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Metadata");

/// A source file: repository, path, digest and declaration span.
pub const Source:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Source");

/// An operation: invocation, parameters and result.
pub const Operation:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Operation");

/// A route: channel, command, provider binding and policy.
pub const Route:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Route");

/// A compatibility or verification obligation.
pub const Obligation:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Obligation");

/// An attempt: result, provenance and evidence.
pub const Receipt:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Receipt");

/// A subscription: an Element naming the artefact it needs before it can run.
///
/// Keyed by `Element/From/Kind`, so re-declaring the same need replaces it and
/// two different needs for one kind from different producers can coexist.
pub const Claim:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Claim");

/// An artefact an Element published: element, kind, address, digest, variant,
/// round.
///
/// Keyed by `Element/Kind`, so a consumer asks by name and a second publish
/// from the same element replaces the first rather than accumulating.
pub const Artefact:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Artefact");

/// The automaton's clock: which round ran, over which input, to which state.
///
/// Keyed by the constant `ClockKey`, because there is exactly one clock per
/// store: a second one would be a second answer to "what round is it".
pub const Clock:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Clock");

/// The key the clock record is stored under.
pub const ClockKey:&str = "Clock";

/// A derivation plan: id, schema, revision, text, digest, derivation.
pub const Plan:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Plan");

/// One transition of one machine: machine, from, event, to, guard.
pub const Machine:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Machine");

/// One rail stop: id, state, seq, digest.
pub const Rail:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Rail");

/// One reducer touch: rail, by, event, state, seq.
pub const Touch:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Touch");

/// One subscriber to one rail: id, rail, consumer, detail.
pub const Subscription:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Subscription");

/// The constraints a composition must satisfy: id, host, required and forbidden
/// capability ids.
pub const Constraint:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Constraint");

/// The active composition and host: id, composition, host.
pub const Selection:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Selection");

/// One reduction event: reducer, seq, output digest, touches.
pub const Reduction:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Reduction");

/// One boundary error contract: id, boundary, kind, code, when, recovery, gate.
pub const Error:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Error");

/// One terminal state: owner, kind, trigger, code, cleanup, gate.
pub const Terminal:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Terminal");

/// One tool need: tool, use wrapper, reason, gate.
pub const Need:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Need");

/// One derived key: family, id, source.
pub const Key:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Key");

/// One registered check: id, subject, reads, severity, message.
pub const Check:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Check");

/// One diagnostic: check, subject, severity, message, digest.
pub const Diagnostic:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Diagnostic");

/// One registered reducer: id, element, kind, reads, writes.
pub const Reducer:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Reducer");

/// One feature: id, element, capability, reducer, macro, checks, rails.
pub const Feature:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Feature");

/// A capability a composition may provide: provider, compiled flag, feature,
/// tokens.
pub const Capability:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Capability");

/// One source tree a capability owns: prefixes, element and fact counts.
pub const Tree:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Tree");

/// How one Element is derived, gated, measured and applied.
pub const Adapter:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Adapter");

/// A proposal awaiting admission: subject, kind, evidence, gate, status.
pub const Candidate:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Candidate");

/// An admitted, reusable tool: digest, reads, writes, gate.
pub const Tool:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Tool");

/// One recorded Console session.
pub const Session:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Session");

/// One recorded Console turn.
pub const Turn:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Turn");

/// One fact family as a declaration: node, callee, arg, fields, key.
pub const FactKind:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("FactKind");

/// One unclaimed AST motif the scan counted.
pub const Mined:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Mined");

/// The lifecycle port of an operating procedure: hooks, contract, machine.
pub const Port:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Port");

/// One procedure step: procedure, profile, input, digest, command, gate,
/// outcome.
pub const Step:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Step");

/// A build composition: id and the capabilities it provides.
pub const Composition:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Composition");

/// A composition's expected compile manifest: included items and forbidden
/// tokens.
pub const Manifest:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Manifest");

/// A registered command: id, module, line, digest, side.
pub const Command:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Command");

/// One landed edit to Land source: path, digests, what the owner requested,
/// gate, verdict.
pub const Change:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Change");

/// A host-condition site: kind, expression, module, line, digest, side.
pub const Condition:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Condition");

/// An extension-host RPC proxy: name, shape interface, module, line, digest,
/// side.
pub const Proxy:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Proxy");

/// A declaration from the pinned source: interface/type/class/enum with members
/// and holes.
pub const Schema:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Schema");

/// An obligation over a landed factor: predicate, expected value, gate and
/// status. status.
pub const Requirement:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Requirement");

/// An IPC channel: the id a `registerChannel('...', ...)` names and the handler
/// it registers.
pub const Channel:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Channel");

/// One service referrer: service row key, symbol, referrer module, context.
pub const Consumer:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Consumer");

/// A substitutable service: decorator id, symbol, module, side, dependents.
///
/// The table's key **follows the derivation, not this comment**: each record's
/// `Resolution.Key` names the field the container actually resolves by, and
/// `Record::Service::Type::Key` reads the store key from it. If the mechanism
/// changes, the key changes with it - which is why a key change is a schema
/// major, never a reinterpretation of the values already stored.
pub const Service:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Service");

/// One VSCode state enum: name, module, line, members.
pub const StateFamily:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("StateFamily");

/// One VSCode `onDid*` event: service, name, signature, module, line.
pub const Event:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Event");

/// One state instance: family, id, version, content digest, flags.
pub const State:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("State");

/// One edit step: state, version from/to, changes, digests, dirty flags.
pub const Delta:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Delta");

/// One position row: family, discovered, modelled, generated, implemented, gap.
pub const Position:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Position");

/// One env key: key, profiles, value.
pub const Env:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Env");

/// One round of the loop: round, input digest, state hash, settled.
pub const Round:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Round");

/// One external reference model: id, source, path, concepts, family.
pub const Reference:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Reference");

/// One decision about a subject: waiver, stub, refusal or mapping.
pub const Decision:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Decision");

/// One substitution: what fills a boundary and how it was verified.
pub const Substitution:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Substitution");

/// One IPC boundary per service: channels, proxies, schemas, hole count.
pub const Boundary:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Boundary");

/// One declared extension point.
pub const ExtensionPoint:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("ExtensionPoint");

/// A reducer attached to a table write: module, table, phase, event, reducer.
pub const Hook:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Hook");

/// A reducer or procedure triggered at a time: id, at, target, kind, repeat.
pub const Schedule:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Schedule");

/// A declared reducer-to-reducer edge: id, from, to, kind, order.
pub const Connection:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Connection");

/// One committed transaction: seq, digest, write set.
pub const Commitlog:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Commitlog");

/// A constant frozen for a build variant: id, variant, kind, target, key,
/// value, digest, derivation.
pub const Freeze:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Freeze");

/// The sealed freeze set of one variant: id, variant, count, digest,
/// derivation.
pub const Lock:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Lock");

/// A read-only derived declaration: id, element, reads, output, derivation.
pub const View:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("View");

/// Which tool produced an artefact, at which profile, under which freeze lock.
pub const Produced_By:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Produced_By");

/// One generated artifact: id, owner, inputs, output, renderer, producer and
/// status.
pub const Generation:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Generation");

/// One organised store concept: id, title, family, source, definition, status,
/// digest.
pub const Concept:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Concept");

/// One typed column of a declared type: table, name, type, default, flags,
/// position.
pub const Column:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Column");

/// One row-level filter: id, table, predicate.
pub const Filter:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Filter");

/// One subscription listener: id, table, predicate, view.
pub const Listener:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Listener");

/// One index declaration: table, name, columns, unique.
pub const Index:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Index");

/// One declared workaround with its cause, regime and retirement.
pub const Workaround:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Workaround");

/// One build-time placement a reducer applies.
pub const Placement:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Placement");

/// One built-in extension the pinned upstream editor declares.
pub const Extension:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Extension");

/// One registered keybinding rule.
pub const Keybinding:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Keybinding");

/// One registered menu item.
pub const Menu:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Menu");

/// One tool or pinned package the update pass requires.
pub const Require:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Require");

/// The authored dependency policy, recorded as one fact row.
pub const Policy:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Policy");

/// One host adapter a dispersion packs for: destination root and frontend dist.
pub const Host:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Host");

/// One artefact a host adapter places: source address, destination and mode.
pub const Host_Entry:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Host_Entry");

/// One surface mechanism the inventory enumerates: plane, collector, status.
pub const Mechanism:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Mechanism");

/// One inventory surface: plane, mechanism, key, provider, source, status.
pub const Surface:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Surface");

/// One rail rule: target rail derived from input rails by kind.
pub const Rule:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Rule");

/// One telemetry point gated by a rail: template, point, tag, rail.
pub const Probe:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Probe");

/// One host contract: the host-neutral ports and their version.
pub const Host_Contract:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Host_Contract");

/// One Element-agnostic export declaration.
pub const Export:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Export");

/// One export dialect: name, version, closed operations and digest.
pub const Dialect:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Dialect");

/// One feature proposal: id, title, intent, owner, status, text and digest.
pub const Proposal:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Proposal");

/// One Recurse reading: proposal, placement, text and digest.
pub const Reading:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Reading");

/// One host provider: one host's bindings of a host contract's ports.
pub const Host_Provider:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Host_Provider");

/// One host override: a per-port overload of a provider binding.
pub const Host_Override:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Host_Override");

/// One host substitution: a reversible host swap with its verification.
pub const Host_Substitution:TableDefinition<
	'static,
	&'static str,
	&'static [u8],
> = TableDefinition::new("Host_Substitution");

/// One host template: a host's implementation of a contract as a template.
pub const HostTemplate:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("HostTemplate");

/// One S2 policy: a rail addressed by an S2 cell with an on/off state.
pub const S2Policy:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("S2Policy");

/// One surface provider: plane, channel, method, kind, handler and state.
pub const Provider:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Provider");

/// One provider state machine edge: surface, from, event, to, guard.
pub const Transition:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("Transition");

/// One control-flow template: kind, steps, ports, args, site.
pub const ControlFlow:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("ControlFlow");

/// One stored projection of a control-flow template for a selection.
pub const FlowProjection:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("FlowProjection");

/// One S2 cell address: key, parent, level, face, token, kind, family, ref.
pub const S2Cell:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("S2Cell");

/// One S2 shape: name, kind, region cover, path, arity, emit digest, status.
pub const S2Shape:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("S2Shape");

/// One S2 invocation: shape, site, args, result, sequence and order.
pub const S2Invocation:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("S2Invocation");

/// One S2 sequence: ordered path, invocation steps and region cover.
pub const S2Sequence:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("S2Sequence");

/// One S2 flow: element, path, sequence steps, inputs, outputs, reducer,
/// checks.
pub const S2Flow:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("S2Flow");

/// One S2 link: a source-to-target edge between files/artifacts and shapes.
pub const S2Link:TableDefinition<'static, &'static str, &'static [u8]> =
	TableDefinition::new("S2Link");
