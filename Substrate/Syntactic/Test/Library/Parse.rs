//! # Syntactic::Test::Library::Parse: categorized test leaves
//!
//! Schema index: declares the test leaves under `Parse/`; each leaf owns one
//! test.

#[path = "Parse/rust_file_summarises_items_and_imports.rs"]
pub mod rust_file_summarises_items_and_imports;

#[path = "Parse/typescript_file_summarises_declarations.rs"]
pub mod typescript_file_summarises_declarations;

#[path = "Parse/a_file_that_does_not_parse_is_refused.rs"]
pub mod a_file_that_does_not_parse_is_refused;

#[path = "Parse/an_unknown_extension_is_refused_by_name.rs"]
pub mod an_unknown_extension_is_refused_by_name;

#[path = "Parse/an_absent_file_is_refused_before_the_parser.rs"]
pub mod an_absent_file_is_refused_before_the_parser;

#[path = "Parse/one_real_element_parses.rs"]
pub mod one_real_element_parses;
