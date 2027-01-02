//! # Hosted::ExtensionManifest::Activation: declared and implicit activation event normalization
//!
//! ## Contract
//!
//! - `Implicit_Activation_Events::Fn(&Value) -> Vec<String>` mirrors upstream
//!   `ImplicitActivationEvents`: every contributes extension point that
//!   registers an `activationEventsGenerator` yields its event (`onCommand:`,
//!   `onLanguage:` only with a language `configuration`, `onView:`,
//!   `onTerminalProfile:`, `onAuthenticationRequest:`, `onWalkthrough:`,
//!   `onCustomEditor:`, `onNotebookSerializer:`, `onRenderer:`, chat and
//!   language-model generators, and the rest of `Generator_Sections::Const`);
//!   events are sorted and deduplicated.
//! - `Normalized_Activation_Events::Fn(<ID>, &Value, &[String]) -> Vec<String>`
//!   is the sorted union of the declared events (with `onUri` rewritten to
//!   `onUri:<lowercase extension id>`) and the implicit events; both are empty
//!   when the manifest has neither `main` nor `browser`.
//!
//! ## Limits
//!
//! - Pure derivation from the manifest value; no manifest file is read here.

pub mod Implicit_Activation_Events;

pub mod Normalized_Activation_Events;
