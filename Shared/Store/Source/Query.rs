//! # Query: the store's facts, as tracked queries
//!
//! ## What this is
//!
//! The in-process derivation graph: one input carrying the rows a caller
//! captured from redb, and tracked functions that derive answers from them -
//! the cfg flags a build script emits, and the artefact rows a consumer asks
//! for.
//!
//! ## Why it exists
//!
//! `EmitCfgFlags` and `Ask` each read the tables and computed an answer
//! themselves. The answer is a function of the rows, so it belongs in the
//! graph: the capture is the input, the answers are memoised against it, and a
//! second question over the same capture does no work.
//!
//! ## What it refuses
//!
//! - I/O inside a query: the capture is created by the caller, so a tracked
//!   function reads only the value it was handed.
//! - A durable cache: the graph lives in one process and dies with it; redb is
//!   the durable state and the input is rebuilt from it.
//! - A second answer: `Emit::Cfg_Flags_From` stays the one implementation; the
//!   query wraps it rather than re-deriving it.

pub mod Artefact;

pub mod Cfg;

pub mod Database;

pub mod Tables;
