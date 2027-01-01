//! # Test: the connective graph vocabulary
//!
//! ## Contract
//!
//! - `Node::Parse` MUST refuse names that fail `Node::Check`: empty, key
//!   delimiters (`:`/`|`) and control characters (tab/newline/CR).
//! - A parsed node MUST round-trip through `Key`.
//! - `Connection::Parse` MUST refuse extra fields and malformed endpoints.
//!
//! ## Limits
//!
//! - Pure parsing only; no graph folding or I/O.

//! Schema index: declares the test leaves under `Test/`; each leaf owns one
//! test.
#[path = "Test/parse_accepts_valid_key_and_round_trips.rs"]
pub mod parse_accepts_valid_key_and_round_trips;

#[path = "Test/parse_refuses_empty_and_unknown_kind.rs"]
pub mod parse_refuses_empty_and_unknown_kind;

#[path = "Test/parse_refuses_key_delimiters.rs"]
pub mod parse_refuses_key_delimiters;

#[path = "Test/parse_refuses_control_characters.rs"]
pub mod parse_refuses_control_characters;

#[path = "Test/connection_parse_refuses_extra_and_malformed_parts.rs"]
pub mod connection_parse_refuses_extra_and_malformed_parts;

#[path = "Test/Carrier.rs"]
pub mod Carrier;
