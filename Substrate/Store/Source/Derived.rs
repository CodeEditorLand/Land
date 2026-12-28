//! # LibraryStore::Derived: typed derived-knowledge rows in redb and BTreeMap views
//!
//! ## Contract
//!
//! - `Publish::Fn` MUST replace each derived kind's table in one redb write
//!   transaction and seal `Metadata/derived/<Kind>` with the kind's schema
//!   (`Land.Derived.<Kind>/1`), scope `global`, provenance, row count and the
//!   canonical row digest.
//! - Rows MUST be the typed `Row::Type` encoded by `Codec::Encode` as versioned
//!   compact binary (`LDK1`), never JSON blobs.
//! - `Read::Fn`, `Read::All::Fn` and `View::Fn` MUST verify the stored schema
//!   and decode every row back into typed records; `View::From_Rows` builds the
//!   same BTreeMap index purely in memory.
//! - Consumers read `View::Rows(<Kind>)` (sorted rows), `View::Get(<Kind>,
//!   <Key>)` or `View::Index(<Kind>, <Column>)`; producers publish from their
//!   Rest/Maintain derivation step, never through a manual script.
//!
//! ## Limits
//!
//! - Owns row transport, validation, schema metadata and read models only; the
//!   derivation logic and the typed Rust/TS source projections stay in their
//!   producing lanes.

pub mod Codec;

pub mod Column;

pub mod Kind;

pub mod Publish;

pub mod Read;

pub mod Replace;

pub mod Row;

pub mod Value;

pub mod View;
