//! # Eliminate::Stage::TypeScript: inline single-use TS/JS bindings, reduce single-return bodies, lazify default imports and inline default-export initialisers
//!
//! ## Contract
//!
//! - `Fn::Fn(Source:&str, FilePath:&str, Options:&Options::ContractOptionsRow)
//!   -> Result::ContractResultType<(Option<String>, usize)>` and
//!   `Checked::Fn(..., Validator::TypeScriptValidator)`: parse one script file
//!   with OXC, resolve every symbol through the semantic model, and inline the
//!   first eligible `const`/`let` declaration per pass until none is left;
//!   return the new text and how many bindings moved, or `(None, 0)`.
//!   `Checked::Fn` runs the supplied error-code counter on the original and
//!   each candidate.
//! - `MUST` inline only a binding that is not mutated, declared with a
//!   `BindingIdentifier`, has an initialiser, has exactly one resolved
//!   reference that is a read and not a write or type reference, is not
//!   exported, passes `Binding::Safe::Fn`, fits `Options.MaxSize` and, unless
//!   `Options.InlineComments` is set, has no leading comment (mechanism:
//!   `continue` guards).
//! - `MUST` inline a single-use function declaration at its one read only when
//!   the read is an ordinary expression position (a plain call callee or an
//!   argument; never a member base, `new` target, superclass, export name,
//!   optional or type-argument call), the read is not inside the declaration's
//!   own body, the declaration is not exported, generic, a generator,
//!   overloaded or `this`-parameterised, the body reads no `this`, `super` or
//!   `arguments`, no name the body reads freely is shadowed in a scope
//!   enclosing the read (`Function::FreeBody::Fn`), and the rewritten text
//!   still parses (mechanism: `Function::Inline::Fn`,
//!   `Function::Forbidden::Fn`, `Entry::Parses::Fn`).
//! - `MUST` refuse a rewrite whose text no longer parses (mechanism:
//!   `Entry::Parses::Fn` in `Entry::Pass::Fn` and `Function::Inline::Fn`).
//! - `MUST` reduce a single-return body to a concise expression: an arrow block
//!   body holding only `return <expression>;` becomes the parenthesised
//!   expression body (object and sequence expressions keep their parentheses),
//!   and an anonymous function expression or anonymous default-export function
//!   with that body becomes the matching arrow when no `this`, `super`,
//!   `arguments` or `new.target` is read, no comment sits outside the
//!   expression, and a variable-bound function expression is referenced only
//!   as a plain call callee (mechanism: `Support::Return::Reduce::Fn`,
//!   `Support::Return::Block::Fn`, `Support::Return::Function::Fn`).
//! - `MUST` convert a static default value import whose reads all sit inside
//!   awaitable arrow or function bodies into
//!   `(await import("<specifier>")).default` at every read, remove its import
//!   declaration, mark each promoted function `async`, wrap a synchronous
//!   return annotation as `Promise<...>`, and add `await` to every local
//!   caller of a promoted named function recursively; keep the import when any
//!   read is a write, type, export name, shorthand property, top-level use,
//!   method, accessor, constructor, generator, class field, static block or
//!   non-awaitable position, when a promoted function cannot reach its callers,
//!   or when the declaration carries a comment (mechanism:
//!   `Support::Import::Lazy::Fn`, `Support::Import::Enclosing::Fn`,
//!   `Support::Import::Identity::Fn`, `Support::Import::Await::CallsOnly`).
//! - `MUST` inline a module-scope `const`/`let`/`var` binding whose
//!   initialiser is read only by the adjacent `export default <Binding>`
//!   statement into that statement, removing the declaration while keeping its
//!   leading comment block and blank separation; a type annotation is carried as
//!   `(<initialiser> satisfies <Type>)`, and a sequence, function or class
//!   initialiser is parenthesised so `export default` keeps it an expression.
//!   Keep the binding when it is mutated, read more than once, not the last
//!   declarator, not immediately before its `export default`, a `using`
//!   declaration, `declare`, or carries a comment outside the initialiser unless
//!   `Options.Body.InlineComments` is set (mechanism:
//!   `Support::Export::Default::Fn`, `Support::Export::Replace::Fn`,
//!   `Support::Export::Remove::Fn`).
//! - `MUST` propagate an exported promoted function across workspace modules
//!   through `Stage::TypeScript::Propagate` (relative, package-export and
//!   tsconfig-path imports plus explicit, local, default and star re-exports),
//!   awaiting every caller and promoting caller functions transitively; refuse
//!   any promotion whose caller shape cannot become async (top-level calls,
//!   methods/accessors/constructors/class fields, anonymous callbacks,
//!   overloads, variable type annotations, type-position references, namespace
//!   imports, `export * as` namespace re-exports) and report the blocker
//!   (mechanism: `Propagate::Plan::Fn::Fn`, `Promotion::Fn`).
//! - `MUST` keep a non-stable initialiser out of a loop, closure or function
//!   body below the declaration (mechanism: `Binding::Stable::Fn`,
//!   `Binding::Escapes::Fn`).
//! - `MUST` refuse a binding whose initialiser's free names are rebound or
//!   shadowed between the declaration and the read (mechanism:
//!   `Analysis::Hazards::AnalysisHazards`, `Analysis::CollectHazards::Fn`).
//! - `MUST` carry a binding's type annotation into the replacement as `(<init>
//!   satisfies <Type>)` so the assignment check and the type survive the inline
//!   (mechanism: `Decl.type_annotation`, `Replacement`).
//! - `MUST` inline an impure or non-movable initialiser only into the statement
//!   immediately after its declaration, only when the read is evaluated before
//!   any effectful expression of that statement, and only when none of the
//!   initialiser's free names appears in an expression evaluated before the
//!   read (mechanism: `Binding::Movable::Fn`, `Analysis::Scan::AnalysisScan`,
//!   `Analysis::Statements::Fn`, `Analysis::EnclosingStatement::Fn`).
//! - `MUST` accept a candidate only when the type checker, where it runs on
//!   both texts, reports no error code with a higher count than the original
//!   had (mechanism: `Validate`, `match`).
//! - Refuses an unsupported extension and a parse diagnostic as
//!   `Error::ContractErrorEnum::Script` (mechanism: `Result`).
//! - `MUST` read the extension-to-`SourceType` mapping and the OXC parse
//!   boundary from `Syntactic::TypeScript::SourceType::Fn::Fn` and
//!   `Syntactic::TypeScript::Parse::Fn::Fn`, not a local extension table or a
//!   direct `Parser::new` (mechanism: `Entry::LanguageOf::Fn`,
//!   `Entry::Pass::Fn`, `Entry::Parses::Fn`).
//!
//! ## Limits
//!
//! - Rewrites one binding, return body, default import or exported default
//!   initialiser per pass; the text is re-parsed before the next candidate is
//!   located.
//! - Cross-file callers of an exported promoted function are propagated by
//!   `Stage::TypeScript::Propagate`; a file with an export refused by that
//!   workspace pass is re-planned through `Stage::TypeScript::Plan` with the
//!   export denied, keeping its static import.
//! - Does not inline `export { X }`, `export { X as default }`, a non-adjacent
//!   declaration, a non-last declarator or a declaration with an inline comment
//!   outside `Options.Body.InlineComments`.
//! - Does not type-check in `Fn::Fn` or when the validator returns `None`; the
//!   candidate is then accepted without that guard.
//! - Does not guarantee the output compiles beyond the error-code count
//!   comparison.
//! - Does not own the parser boundary; `Syntactic::TypeScript` owns the
//!   extension map, the OXC parser and the diagnostic projection.

mod Support;

pub mod Checked;

pub mod Fn;

pub mod Plan;

pub mod Promotion;

pub mod Propagate;

pub mod Validator;

#[cfg(test)]
mod Tests;

pub(crate) use Support::Edit::Leading;
