//! # Hosted::ErrorTaxonomy::Boundary: the Hosted result and error boundary helpers
//!
//! ## Contract
//!
//! - `Map_Result::Fn` turns a free-text `Result<T, String>` into a typed
//!   `Failure::Struct`; `Map_Error::Fn` does the same for any `Display` error.
//! - `Fallback` supplies the code when the text carries no recognizable code or
//!   phrase; the original text is preserved in `Raw`.
//!
//! ## Limits
//!
//! - Pure mapping; callers own I/O and reporting.

pub mod Map_Error;

pub mod Map_Result;
