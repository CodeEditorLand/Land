//! # LibraryStore::Workflow::Procedure: the pure machinery every operating procedure shares
//!
//! ## Contract
//!
//! - `Plan` MUST derive one `Pending` step per non-retire hook in port order
//!   with digest over `profile|input|hook`; `Plan_Digest` MUST seal
//!   `ID|Profile|Digest` sorted and joined by `;`.
//! - `Advance` MUST move `Pending -> Ran|Refused` or `Ran -> Settled`,
//!   recording digest, command, gate and receipt; `Export_Handlers` MUST name
//!   every non-retire hook of `Procedure/Export`.
//! - `Settle` MUST settle only a fully `Ran` plan with one receipt id;
//!   `Receipt` MUST derive output as plan digest, revision as input, rule as
//!   procedure id, element `Maintain`, verdict `admitted`.
//! - Empty profile/plan, retire-only port, unknown hook/outcome/transition,
//!   missing digest, empty receipt id or wrong prefix, or any unsettled step
//!   MUST be refused naming the step.
//!
//! ## Limits
//!
//! - Plan, transition and receipt are functions of rows; every procedure shares
//!   this machinery.
//! - A runner supplies only per-hook handlers.
//!
//! ## Categories
//!
//! - `Planning` groups the pure plan machinery: `Plan`, `Plan_Digest`,
//!   `Receipt`, `Advance` and `Settle`.
//! - `Handlers` groups the hook lists and runner entry: `Export_Handlers`,
//!   `Infer_Handlers`, `Substitute_Handlers` and `Dispatch`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Procedure::<Child>`) remains valid.

#[path = "Procedure/Planning.rs"]
pub mod Planning;

#[path = "Procedure/Handlers.rs"]
pub mod Handlers;

pub use Planning::*;

pub use Handlers::*;
