//! # Eliminate::Stage::TypeScript::Support::Import: lazy dynamic imports for default value bindings
//!
//! ## Contract
//!
//! - `Declaration::Fn`: the import declarations with exactly one default
//!   specifier, a value import, no phase and no attributes.
//! - `Enclosing::Fn`: the nearest enclosing arrow or function body around one
//!   read, refusing a read outside a function body or under a class field,
//!   static block, class, method or object-method barrier.
//! - `Await::Caller`/`Await::NeedsParens`: whether a reference is a direct call
//!   callee and whether the awaited call replacement needs parentheses in its
//!   parent expression.
//! - `Async::ReturnWrap`: the `Promise<Type>` wrap for a synchronous return
//!   type annotation that is not already `Promise<...>`.
//! - `Identity::Fn`: the function identity whose local callers can receive
//!   `await`: a named declaration, a variable-bound arrow or function, or a
//!   default export; every reference must be a plain call callee.
//! - `Lazy::Fn`: the pass entry. A static default import whose reads all sit in
//!   awaitable function bodies becomes `(await import("<specifier>")).default`
//!   at every read, the import declaration is removed, each containing function
//!   becomes `async` with a `Promise<...>` return type, and local callers of
//!   every promoted function gain `await` recursively.
//!
//! ## Limits
//!
//! - Keeps named, namespace, type-only, side-effect and attribute imports; keeps
//!   class and object methods, accessors, constructors, generators, class
//!   fields, static blocks, decorators, top-level reads, shorthand object
//!   properties and export names.
//! - Keeps the import when a promoted function's signature change cannot reach
//!   its callers (an anonymous callback or property value).
//! - One import per pass; the caller re-parses before the next.

#[path = "Import/Async.rs"]
pub(in crate::Stage::TypeScript) mod Async;

#[path = "Import/Await.rs"]
pub(in crate::Stage::TypeScript) mod Await;

#[path = "Import/Declaration.rs"]
pub(in crate::Stage::TypeScript) mod Declaration;

#[path = "Import/Enclosing.rs"]
pub(in crate::Stage::TypeScript) mod Enclosing;

#[path = "Import/Identity.rs"]
pub(in crate::Stage::TypeScript) mod Identity;

#[path = "Import/Lazy.rs"]
pub(in crate::Stage::TypeScript) mod Lazy;
