//! # Hosted::ExtensionCompatibility::Proposal: API proposal declaration, grant and evaluation
//!
//! ## Contract
//!
//! - `Proposals_Of::Fn(&Value) -> Vec<String>`: the `enabledApiProposals` a
//!   manifest value declares, sorted and deduplicated; accepts the array form
//!   and the object-keys form.
//! - `Declared_Proposals::Fn(&Manifest) -> Vec<String>`: the proposals a parsed
//!   manifest declares (already sorted/deduplicated by
//!   `Hosted::ExtensionManifest::Parse::Fn`).
//! - `Proposal_Allowed::Fn(&Declared, &Granted, Proposal) -> Compatibility`:
//!   one proposal must be both declared by the extension and granted by the
//!   product (`ProposalNotDeclared` or `ProposalNotGranted`).
//! - `Evaluate_Proposals::Fn(&Declared, &Granted, &Requested) ->
//!   Compatibility`: evaluates every requested proposal and combines the
//!   refusals.
//!
//! ## Limits
//!
//! - This is the single owner of `enabledApiProposals` decisions; evaluation is
//!   against the caller-supplied grant list and never reads `product.json`.

pub mod Declared_Proposals;

pub mod Evaluate_Proposals;

pub mod Proposal_Allowed;

pub mod Proposals_Of;
