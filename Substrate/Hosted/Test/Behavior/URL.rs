//! # Hosted::Test::Behavior::URL: URL helper regression
//!
//! ## Contract
//!
//! - `From_Path_And_Scheme_Follow_File_URL_Rules`: `From_Path` renders a
//!   canonical `file:///` URL with percent-encoded spaces; `Scheme` folds
//!   ASCII case and refuses a Windows drive prefix.
//! - `Build_Reference_Emits_Authority_Slashes_Only_When_Required`: the raw
//!   reference builder follows the `file`/authority rule.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "URL/From_Path_And_Scheme_Follow_File_URL_Rules.rs"]
pub mod From_Path_And_Scheme_Follow_File_URL_Rules;

#[path = "URL/Build_Reference_Emits_Authority_Slashes_Only_When_Required.rs"]
pub mod Build_Reference_Emits_Authority_Slashes_Only_When_Required;
