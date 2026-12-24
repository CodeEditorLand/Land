//! # Eliminate::Test::Syntactic::Mountain::Binding::Argument: categorized test leaves
//!
//! Schema index: declares the test leaves under `Argument/`; each leaf owns one
//! test.

#[path = "Argument/CallArgumentCollidesWithReceiver.rs"]
pub mod CallArgumentCollidesWithReceiver;

#[path = "Argument/MountainContextDtoIntoFnArg.rs"]
pub mod MountainContextDtoIntoFnArg;

#[path = "Argument/NegatedBoolGuardInlined.rs"]
pub mod NegatedBoolGuardInlined;

#[path = "Argument/OptionBindingIntoMatchScrutinee.rs"]
pub mod OptionBindingIntoMatchScrutinee;

#[path = "Argument/ChainIntoMatchDiscriminant.rs"]
pub mod ChainIntoMatchDiscriminant;
