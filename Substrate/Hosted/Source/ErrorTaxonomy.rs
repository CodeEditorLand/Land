//! # Hosted::ErrorTaxonomy: one authored error-code taxonomy with generated Rust and TypeScript projections
//!
//! ## Contract
//!
//! - `Entry::Table::Const` is the ONE authored error-code table: every row
//!   carries a stable dotted `Code`, a Rust `Variant`, the legacy
//!   `Error_Common::Enum` variant it comes from (`From_Enum`) and converts back
//!   to (`To_Enum`), an optional TS legacy `type` tag (`Legacy`), `Category`,
//!   `Severity`, a `{Placeholder}` `Message` template and its gRPC
//!   (`gRPC`/`gRPC_Name`), HTTP (`HTTP`), Tauri (`Tauri`) and RPC (`RPC`)
//!   codes.
//! - `Lookup::Find::Fn` is the exact lookup; `Lookup::Classify::Fn` never fails
//!   and resolves an unknown code to `common.internal.unknown` while
//!   `Failure::Struct::Raw_Code` keeps the original text.
//!   `Message::Render_Message::Fn` fills `{Placeholder}` names and leaves
//!   unknown placeholders untouched.
//! - `Entry::Struct` exposes the generated message-catalog columns: `NLS_Key`
//!   (`error.<code>`), `Default_Template`, `Field_Names` (template
//!   placeholders), `Telemetry_Event` (`land:{tier}:error` for Warn/Error,
//!   empty otherwise) and `Log_Tag` (`mountain.<tag>.<event>` -> `<tag>`, else
//!   the first dotted segment). `Hosted::Diagnostic::MessageCatalog` joins
//!   these rows with the diagnostic message rows into one generated catalog.
//! - `Wire::From_gRPC::Fn`, `Wire::From_HTTP::Fn`, `Wire::From_Tauri::Fn` and
//!   `Wire::From_RPC::Fn` are the reverse mappings from wire codes to the
//!   canonical row for that status; unknown statuses resolve to
//!   `common.internal.unknown`.
//! - `Boundary::Map_Result::Fn` and `Boundary::Map_Error::Fn` are the Hosted
//!   result/error boundary helpers: they turn a free-text `Result<T, String>`
//!   (or any `Display` error) into a typed `Failure::Struct` with a stable
//!   code, category, severity and rendered message, preserving the original
//!   text in `Raw`. `Lookup::Classify_Text::Fn` recognizes a leading `code: `
//!   prefix and the common filesystem/transport/serialization phrases before
//!   falling back to the caller's code.
//! - `Render::Rust::Fn`, `Render::TypeScript::Fn` and
//!   `Render::TypeScriptConstants::Fn` render the checked-in typed projections
//!   (`Element/Common/Configuration/Source/Generated/ErrorTaxonomy.rs`,
//!   `Element/Common/TypeScript/Function/ErrorTaxonomy.ts` and the compact
//!   `Element/Common/TypeScript/Function/ErrorTaxonomy/Constants.ts`). All are
//!   pure functions of `Entry::Table::Const`; Common's build script regenerates
//!   them on every build with `rerun-if-changed` on this module and its leaf
//!   tree. The main TypeScript module imports and re-exports the compact
//!   constants module so constant-only consumers never evaluate the descriptor
//!   table or serializer.
//!
//! ## Limits
//!
//! - Pure `std`: no I/O, no clock, no serialization crate; the build script
//!   owns writing the rendered files.
//! - Boundary-only codes (transport, RPC, Tauri) convert to
//!   `Error_Common::Enum` through `IPCError` or `SerializationError`; that
//!   legacy round-trip is intentionally lossy and callers that need the exact
//!   code keep the typed `Code` value.
//! - Messages are human-readable templates, never the identity of an error: the
//!   identity is always `Code`.
//!
//! ## Categories
//!
//! - `Vocabulary` owns the `Category::Enum`, `Severity::Enum` and `Shape::Enum`
//!   closed vocabularies.
//! - `Entry` owns the authored row (`Struct`), its method leaves and the one
//!   authored `Table::Const`; `Failure` owns the typed boundary failure row
//!   (`Struct`) and its constructors.
//! - `Lookup` owns exact lookup, catch-all classification and free-text
//!   classification; `Wire` owns the gRPC/HTTP/Tauri/RPC mappings.
//! - `Message` owns template rendering and field schemas; `Catalog` owns the
//!   NLS/telemetry/log catalog columns; `Boundary` owns the Hosted result/error
//!   mapping helpers.
//! - `Render` owns the pure generated Rust and TypeScript projection renderers.
//!
//! Schema index: this file declares its children only; `Test` holds the unit
//! tests.

pub mod Boundary;

pub mod Catalog;

pub mod Entry;

pub mod Failure;

pub mod Lookup;

pub mod Message;

pub mod Render;

pub mod Vocabulary;

pub mod Wire;

#[cfg(test)]
mod Test;
