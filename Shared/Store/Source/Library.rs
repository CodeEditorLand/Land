//! # Store: the store's schema and the Notice an Element polls with
//!
//! ## What this is
//!
//! The part of the knowledge store every Element must agree on: the table
//! names, and the macro that generates an Element's Notice - its identity, its
//! needs, and a read-only `Poll` against the store.
//!
//! ## Why it exists
//!
//! It sits below the Elements so any of them may depend on it. Maintain keeps
//! the verbs (Publish, Ask, Claim, Tick); an Element only needs to announce
//! itself and ask whether it can run.
//!
//! ## What it refuses
//!
//! - A write from a Notice: `Poll` opens the store read-only, because an
//!   Element whose answer depended on its own writes would never be told "not
//!   yet".

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code
)]

#[macro_use]
pub mod Template;

#[macro_use]
pub mod Family;

pub mod Address;

pub mod Ask;

pub mod Vocabulary;

pub mod Change;

pub mod Channel;

pub mod Command;

pub mod Condition;

pub mod Boundary;

pub mod Capability;

pub mod Tree;

pub mod Adapter;

pub mod Candidate;

pub mod Tool;

pub mod Session;

pub mod Turn;

pub mod FactKind;

pub mod Mined;

pub mod Port;

pub mod Step;

pub mod Procedure;

pub mod Host;

pub mod HostEntry;

pub mod Hook;

pub mod Schedule;

pub mod Connection;

pub mod Commitlog;

pub mod Migration;

pub mod Freeze;

pub mod Lock;

pub mod View;

pub mod ProducedBy;

pub mod Context;

pub mod Concept;

pub mod Column;

pub mod Filter;

pub mod Listener;

pub mod Index;

pub mod Fanout;

pub mod Stream;

pub mod Consumer;

pub mod Cascade;

pub mod Check;

pub mod Claim;

pub mod Composition;

pub mod Derive;

pub mod Constraint;

pub mod Feature;

pub mod Keybinding;

pub mod Keys;

pub mod Error;

pub mod Event;

pub mod StateFamily;

pub mod State;

pub mod Substitution;

pub mod Decision;

pub mod Delta;

pub mod Derived;

pub mod Position;

pub mod Extension;

pub mod Workaround;

pub mod Obligation;

pub mod Witness;

pub mod Placement;

pub mod ExtensionPoint;

pub mod Env;

pub mod Require;

pub mod Policy;

pub mod Round;

pub mod Reference;

pub mod Replay;

pub mod Need;

pub mod Terminal;

pub mod Eval;

pub mod Emit;

pub mod Machine;

pub mod Menu;

pub mod Manifest;

pub mod Model;

pub mod Open;

pub mod Plan;

pub mod Poll;

pub mod Junction;

pub mod Project;

pub mod Projector;

pub mod Verifier;

pub mod Proxy;

pub mod Publish;

pub mod Receipt;

pub mod Reducer;

pub mod Reduction;

pub mod Reduce;

pub mod Rail;

#[cfg(feature = "Query")]
pub mod Query;

pub mod Requirement;

pub mod Route;

pub mod Rows;

pub mod Requirements;

pub mod Schema;

pub mod Selection;

pub mod Service;

pub mod Subscription;

pub mod Snapshot;

pub mod Table;

pub mod Transitions;

pub mod Mechanism;

pub mod Surface;

pub mod Rule;

pub mod Probe;

pub mod HostContract;

pub mod HostProvider;

pub mod HostOverride;

pub mod HostSubstitution;

pub mod Seal;

pub mod Provider;

pub mod Transition;

pub mod ControlFlow;

pub mod FlowProjection;

pub mod S2Cell;

pub mod S2Shape;

pub mod S2Invocation;

pub mod S2Sequence;

pub mod S2Flow;

pub mod S2Link;

pub mod Join;

pub mod S2Reflow;

pub mod HostTemplate;

pub mod S2Policy;

pub mod S2Gate;

pub mod S2Query;
