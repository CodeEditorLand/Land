//! # Eliminate::Stage::TypeScript::Propagate: propagate promoted async signatures across workspace modules
//!
//! ## Contract
//!
//! - `Alias`: package-manifest and tsconfig path alias rules, path normalization
//!   and specifier resolution (relative files, package exports, tsconfig paths,
//!   extension remapping `.js` to `.ts`/`.tsx`/`.js` and index modules).
//! - `Module::ModuleRow`: one workspace module path and its current text.
//! - `Plan::Fn(Modules, Promotions, Aliases) -> Outcome`: resolve every importer
//!   of a promoted export across files/packages and re-export chains (explicit
//!   re-exports, `export default <Binding>`, and `export *`), apply
//!   `Support::Promote::Fn` to each importer binding, await every call site,
//!   promote caller functions with `Promise<...>` return annotations, and repeat
//!   transitively until no caller changes; return the updated module texts or
//!   concrete blockers naming the originating promotion.
//!
//! ## Limits
//!
//! - Text-only: reads no filesystem and resolves only among the supplied
//!   `Modules` and `Aliases`; CLIEliminate owns workspace reading and manifests.
//! - A blocker refuses the originating promotion in the CLI, which re-plans the
//!   origin file with that export denied; `Plan` never writes partial edits on
//!   `Blocked`.
//! - Caller shapes that cannot become `async` (top-level calls, methods,
//!   accessors, constructors, class fields, anonymous callbacks, variable type
//!   annotations, overloads, type-position references, namespace imports and
//!   `export * as` namespace re-exports) are reported as blockers.

pub mod Alias;

pub mod Module;

pub mod Plan;

#[cfg(test)]
mod Tests;

#[path = "Propagate/Scan.rs"]
pub(super) mod Scan;
