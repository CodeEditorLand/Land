//! # Projective::Test::File: projection writes, gates and digests
//!
//! ## Contract
//!
//! - `Digest_Of::Fn` MUST return the lowercase SHA-256 hex of its text;
//!   `Hex::Fn` MUST return lowercase zero-padded hex.
//! - `Write::Fn` MUST refuse an empty file name without creating a directory
//!   and MUST write `<Dir>/Model/<File>`.
//! - `Write::Fn` MUST skip rewriting when the file already has the same bytes.
//! - `Gate::Fn` MUST accept a matching projection, refuse a missing one, and
//!   refuse a stale one naming both actual and expected digests.
//!
//! ## Limits
//!
//! - Writes only inside per-test scratch directories under the system temp
//!   directory, removed on drop; no store or repository files are touched.
//!
//! Because: projections are committed artifacts and their digest gate must
//! catch stale or missing bytes before they land.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

#[path = "File/Digest_And_Hex_Are_Lowercase_SHA256.rs"]
mod Digest_And_Hex_Are_Lowercase_SHA256;

#[path = "File/Scratch.rs"]
mod Scratch;

#[path = "File/Write_Refuses_Empty_File_Name_Without_Creating_Model.rs"]
mod Write_Refuses_Empty_File_Name_Without_Creating_Model;

#[path = "File/Write_Writes_Model_And_Gate_Verifies_Digests.rs"]
mod Write_Writes_Model_And_Gate_Verifies_Digests;
