//! # Syntactic::Test::Library::TypeScript: categorized test leaves
//!
//! Schema index: declares the test leaves under `TypeScript/`; each leaf owns
//! one test.

#[path = "TypeScript/the_source_type_mapper_covers_every_script_extension.rs"]
pub mod the_source_type_mapper_covers_every_script_extension;

#[path = "TypeScript/the_parse_entry_returns_program_and_diagnostics.rs"]
pub mod the_parse_entry_returns_program_and_diagnostics;

#[path = "TypeScript/ast_rewrite_import_and_call_helpers.rs"]
pub mod ast_rewrite_import_and_call_helpers;

#[path = "TypeScript/ast_rewrite_pass_uses_span_edits.rs"]
pub mod ast_rewrite_pass_uses_span_edits;

#[path = "TypeScript/emit_escapes_script_json_css_and_html.rs"]
pub mod emit_escapes_script_json_css_and_html;

#[path = "TypeScript/source_edit_constructor_refuses_invalid_spans.rs"]
pub mod source_edit_constructor_refuses_invalid_spans;

#[path = "TypeScript/bind_replaces_placeholders_and_minifies.rs"]
pub mod bind_replaces_placeholders_and_minifies;

#[path = "TypeScript/minified_emit_compacts_and_round_trips.rs"]
pub mod minified_emit_compacts_and_round_trips;

#[path = "TypeScript/rewritten_output_parses_and_is_not_rewritten_twice.rs"]
pub mod rewritten_output_parses_and_is_not_rewritten_twice;

#[path = "TypeScript/facade_reexports_preserve_upstream_types.rs"]
pub mod facade_reexports_preserve_upstream_types;

#[path = "TypeScript/parse_type_and_emit_const_helpers.rs"]
pub mod parse_type_and_emit_const_helpers;

#[path = "TypeScript/import_specifier_collects_ast_specifiers.rs"]
pub mod import_specifier_collects_ast_specifiers;

#[path = "TypeScript/typed_module_extensions_render_and_refuse.rs"]
pub mod typed_module_extensions_render_and_refuse;
