//! # CLI::Run::Lifecycle::Unwrap: the `Unwrap` verb
//!
//! ## Contract
//!
//! - `Fn(Result:Result<T, String>) -> T`: the `Unwrap` verb handler; reads the
//!   argv-shaped `Arguments` built by `CLI::Run::Fn`.
//!
//! ## Limits
//!
//! - Owns one verb; the dispatcher is `CLI::Run::Fn`.

/// Unwrap a store result, exiting with the store error on failure.
pub fn Fn<T>(Result:Result<T, String>) -> T {

	S!(Take_Ok(Result, Value, Why, {
		eprintln!("store: {Why}");

		std::process::exit(1);
	}))
}
