//! # Eliminate::Stage::TypeScript::Propagate::Plan: await and promote cross-file callers of promoted exports
//!
//! ## Contract
//!
//! - `Fn(Modules:&[ModuleRow], Promotions:&[PromotionRow], Aliases:&[Alias::Rule]) -> Outcome`:
//!   build the module text map and import/export scan, compute the re-export
//!   closure of the promoted exports (explicit re-exports, local
//!   `export { Imported as Name }`, `export default Imported`, `export *`),
//!   resolve every importer binding of a closure export across relative,
//!   package-alias and tsconfig-path specifiers, promote that binding through
//!   `Support::Promote::Fn::Fn`, and repeat until no caller change and no new
//!   promoted export remains.
//! - `MUST` return `Outcome::Blocked` with concrete `BlockerRow`s naming the
//!   originating `PromotionRow`, the caller module and the reason when a caller
//!   shape cannot become `async` (namespace imports used in a module exposing a
//!   promoted export, `export * as` namespace re-exports, top-level/method/
//!   accessor/constructor/class-field calls, anonymous callbacks, overloads,
//!   variable type annotations, type-position references, non-call value uses,
//!   overlapping edits or an unparseable rewrite).
//! - `MUST` return `Outcome::Updated` only when every promotion propagated or
//!   was refused as a blocker; a `Blocked` outcome leaves no partial result for
//!   the CLI to write (the CLI denies the origin export and re-plans).
//!
//! ## Limits
//!
//! - Text-only and workspace-snapshot based: only supplied module keys resolve;
//!   comments, formatting and import/export declarations are preserved by byte
//!   splices.
//! - A blocker refuses the originating promotion rather than partially editing
//!   its callers; a type declaration that duplicates a promoted signature without
//!   referencing its symbol is not detectable statically here.
//!
//! ## Hierarchy
//!
//! - 10 one-export leaves under `Plan/`: PromotionRow (Struct), BlockerRow (Struct), Outcome (Enum), ClosureRow (Struct), Applied (Struct), Fn (Fn), Resolve (Fn), ApplyImport (Fn), FindImportSymbol (Fn), NamespaceUsed (Fn).

#[path = "Plan/PromotionRow.rs"]
pub mod PromotionRow;

#[path = "Plan/BlockerRow.rs"]
pub mod BlockerRow;

#[path = "Plan/Outcome.rs"]
pub mod Outcome;

#[path = "Plan/ClosureRow.rs"]
pub mod ClosureRow;

#[path = "Plan/Applied.rs"]
pub mod Applied;

#[path = "Plan/Fn.rs"]
pub mod Fn;

#[path = "Plan/Resolve.rs"]
pub mod Resolve;

#[path = "Plan/ApplyImport.rs"]
pub mod ApplyImport;

#[path = "Plan/FindImportSymbol.rs"]
pub mod FindImportSymbol;

#[path = "Plan/NamespaceUsed.rs"]
pub mod NamespaceUsed;
