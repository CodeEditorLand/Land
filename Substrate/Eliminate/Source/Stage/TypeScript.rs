//! # Eliminate::Stage::TypeScript: inline single-use TS/JS bindings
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
//! - Inlines one binding per pass; the text is re-parsed before the next
//!   binding is located.
//! - Does not type-check in `Fn::Fn` or when the validator returns `None`; the
//!   candidate is then accepted without that guard.
//! - Does not guarantee the output compiles beyond the error-code count
//!   comparison.
//! - Does not own the parser boundary; `Syntactic::TypeScript` owns the
//!   extension map, the OXC parser and the diagnostic projection.

mod Support;

pub mod Checked;

pub mod Fn;

pub mod Validator;

#[cfg(test)]
mod Tests;

pub(crate) use Support::Edit::Leading;
