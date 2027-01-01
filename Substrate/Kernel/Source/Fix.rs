//! # Kernel::Fix: the bounded fixed-point driver
//!
//! ## Contract
//!
//! - `Run::Fn(<Initial>, <Max_Passes>, <Step>) -> (<State>, <Pass>)`: calls
//!   `<Step>(<State>, <Pass>)` until the returned state equals the previous
//!   state (fixed point) or `<Max_Passes>` passes run; returns the settled
//!   state and the pass where equality held.
//! - `MUST` return `Error::FixErrorEnum::Step(<Fault>)` on the first step
//!   error.
//! - `MUST` return `Error::FixErrorEnum::Oscillates { Passes, State }` when a
//!   state repeats an earlier pass (a cycle, not a fixed point).
//! - `MUST` return `Error::FixErrorEnum::Unsettled { Passes, State }` when
//!   `<Max_Passes>` passes finish without equality or repetition.
//! - `<Max_Passes>` of `0` returns `Unsettled` with `Passes: 0`.
//!
//! ## Limits
//!
//! - Equality is `PartialEq` on `<State>`; the driver does not hash or
//!   canonicalise.
//! - No side effects: `<Step>` owns I/O and writes; the driver only sequences
//!   passes and counts them.
//! - Not every fold is a fixed point: `Connective::Fold` and
//!   `Lexical::Declare::Folder` are single-pass folds and do not use this
//!   driver.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Error;

pub mod Run;
