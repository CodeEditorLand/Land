//! # Hosted::ExtensionCompatibility: one typed extension compatibility resolver
//!
//! ## Contract
//!
//! - `Answer::Compatibility::Enum` and `Answer::Refusal::Enum` are the one
//!   typed answer/refusal shape for extension compatibility decisions; a
//!   refusal always names the domain (engine range, platform, proposal,
//!   dependency, VSIX field or pin) and the concrete offending value.
//! - `Range::Satisfies::Fn`, `Range::Normalize_Range::Fn`,
//!   `Range::Accepts::Fn`, `Range::Exact_Pin::Fn` and
//!   `Range::Version_Order::Fn` own npm-style version ranges used by package
//!   placement, `engines.node` and `engines.npm` checks, and peer-dependency
//!   checks.
//! - `Engine::Engine_Range_Allows::Fn`, `Engine::Engine_Range_Allows_At::Fn`,
//!   `Engine::Is_Engine_Compatible::Fn` and
//!   `Engine::Is_Engine_Compatible_At::Fn` own VS Code's `engines.vscode`
//!   grammar and semantics (`*`, caret, `>=`, wildcards, specificity, the
//!   `<1.0.0` rule and the `-YYYYMMDD[HH[MM]]` product-date suffix).
//! - `Engine::Evaluate_Engine_Range_At::Fn` and
//!   `Engine::Evaluate_Engine_At::Fn` return the same answer with typed refusal
//!   reasons instead of only a boolean.
//! - `Version::Compare_Version::Fn`, `Version::Parse_Version_Core::Fn` and
//!   `Version::Is_PreRelease::Fn` own semver ordering for marketplace rows and
//!   runtime duplicate-version selection; `Range::Version_Order::Fn` keeps the
//!   placement ordering contract (prerelease pins and build metadata)
//!   unchanged.
//! - `TargetPlatform::Current_Target_Platform::Fn`,
//!   `TargetPlatform::Preferred_Platform::Fn`,
//!   `TargetPlatform::Platform_Rank::Fn`,
//!   `TargetPlatform::Normalize_Target_Platform::Fn`,
//!   `TargetPlatform::Target_Platform_Compatible::Fn`,
//!   `TargetPlatform::Target_Platform_From_Manifest::Fn`,
//!   `TargetPlatform::Target_Platform_From_Folder::Fn` and
//!   `TargetPlatform::Target_Platform_From_File_Name::Fn` own VS Code
//!   target-platform spelling, host detection and compatibility for
//!   marketplace, VSIX install and the runtime scanner.
//! - `Proposal::Proposals_Of::Fn`, `Proposal::Declared_Proposals::Fn`,
//!   `Proposal::Proposal_Allowed::Fn` and `Proposal::Evaluate_Proposals::Fn`
//!   own API proposal declaration/grant/usage decisions; this is the single
//!   owner of `enabledApiProposals` decisions (the authorization evaluator
//!   evaluates declared manifest permissions only);
//!   `Dependency::Declared_Dependencies::Fn`,
//!   `Dependency::Declared_Dependencies_Of::Fn`,
//!   `Dependency::Declared_Pack::Fn`, `Dependency::Declared_Pack_Of::Fn`,
//!   `Dependency::Missing_Dependencies::Fn` and
//!   `Dependency::Evaluate_Dependencies::Fn` own extension dependency parsing
//!   and missing-dependency refusals.
//! - `VSIX::Is_Safe_Field::Fn`, `VSIX::Validate_Field::Fn`,
//!   `VSIX::Is_Safe_Pin_Segment::Fn`, `VSIX::Manifest_Facts::Fn`,
//!   `VSIX::Pin_Matches_Manifest::Fn`,
//!   `Version::Is_Valid_Semantic_Version::Fn`,
//!   `TargetPlatform::Is_Safe_Registry_Segment::Fn`,
//!   `Dependency::Same_Extension_ID::Fn` and
//!   `Dependency::Is_Valid_Extension_ID::Fn` own the VSIX manifest/pin
//!   constraints used by installation and built-in pin staging.
//! - `Resolver::Resolve::Fn` is the one typed entry point over an
//!   already-parsed `ExtensionManifest::Manifest::Struct`;
//!   `Resolver::Parse_And_Resolve::Fn` parses through the one shared
//!   `Hosted::ExtensionManifest::Parse::Fn` owner first, so no consumer
//!   re-reads `package.json` or invents its own compatibility rule.
//!
//! ## Limits
//!
//! - Pure value evaluation; archive IO, network access and filesystem staging
//!   stay with their existing owners.
//! - The npm range grammar does not model `!=`, `npm:` aliases, tags or
//!   `workspace:`/`file:` specs; those remain unknown (`None`) rather than a
//!   false mismatch.
//! - A prerelease/build suffix is ignored by npm range checks and by the
//!   numeric core of `Range::Version_Order::Fn`, matching the existing
//!   placement contract.
//! - API proposals are evaluated against the caller-supplied grant list; this
//!   module does not read `product.json`.
//!
//! ## Hierarchy
//!
//! - `Answer`: `Compatibility` (with `Combine`, `Is_Compatible`, `Refuse` and
//!   `Refusals` method leaves) and `Refusal` (with `ImplDisplay`).
//! - `Version`: `Compare_Core`, `Compare_Pre`, `Compare_Version`,
//!   `Is_PreRelease`, `Is_Semver_Identifier`, `Is_Valid_Semantic_Version` and
//!   `Parse_Version_Core`; the first two and the identifier check are private
//!   helpers.
//! - `Range`: `Accepts`, `Exact_Pin`, `Normalize_Range`, `Satisfies`,
//!   `Version_Order` and the internal `Parse` category (`Range_Version`,
//!   `Prim`, `Parse_Range_Host`, `Range_Alternative`, `Range_Check`,
//!   `Range_Components`, `Range_Expand`, `Range_Split_Op`).
//! - `Engine`: `Engine_Range_Allows`, `Engine_Range_Allows_At`,
//!   `Evaluate_Engine_At`, `Evaluate_Engine_Range_At`, `Is_Engine_Compatible`,
//!   `Is_Engine_Compatible_At` and the internal `Parse` category
//!   (`Engine_Range`, `Engine_Range_Matches`, `Parse_Engine_NotBefore`,
//!   `Parse_Engine_Range`, `Parse_Product_Date`).
//! - `TargetPlatform`: `Current_Target_Platform`, `Is_Safe_Registry_Segment`,
//!   `Normalize_Target_Platform`, `Platform_Rank`, `Preferred_Platform`,
//!   `Target_Platform_Compatible`, `Target_Platform_From_File_Name`,
//!   `Target_Platform_From_Folder` and `Target_Platform_From_Manifest`.
//! - `Proposal`: `Declared_Proposals`, `Evaluate_Proposals`, `Proposal_Allowed`
//!   and `Proposals_Of`.
//! - `Dependency`: `Declared_Dependencies`, `Declared_Dependencies_Of`,
//!   `Declared_Pack`, `Declared_Pack_Of`, `Evaluate_Dependencies`,
//!   `Is_Valid_Extension_ID`, `Missing_Dependencies` and `Same_Extension_ID`.
//! - `VSIX`: `Is_Safe_Field`, `Is_Safe_Pin_Segment`, `ManifestFacts`,
//!   `Manifest_Facts`, `Pin_Matches_Manifest` and `Validate_Field`.
//! - `Resolver`: `Request` (with `Default`), `Resolve` and `Parse_And_Resolve`.
//! - `Test`: one leaf per original unit test under its source domain category.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Answer;

pub mod Version;

pub mod Range;

pub mod Engine;

pub mod TargetPlatform;

pub mod Proposal;

pub mod Dependency;

pub mod VSIX;

pub mod Resolver;

#[cfg(test)]
mod Test;
