//! # Factory::Test::Expand::Report: expansion records, manifests and digests
//!
//! ## Contract
//!
//! - `Report::Record`, `Report::Manifest` and `Report::DigestOf` MUST round
//!   trip, refuse malformed lines and delegate the digest to the backplane.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Report/Digest_Of_Delegates_To_Backplane.rs"]
pub mod Digest_Of_Delegates_To_Backplane;

#[path = "Report/Manifest_Text_Parse_Digest_Round_Trip_And_Refusal.rs"]
pub mod Manifest_Text_Parse_Digest_Round_Trip_And_Refusal;

#[path = "Report/Manifest_Write_And_Read_Round_Trip.rs"]
pub mod Manifest_Write_And_Read_Round_Trip;

#[path = "Report/Report_Record_Folds_Tabs_And_Newlines_To_One_Line.rs"]
pub mod Report_Record_Folds_Tabs_And_Newlines_To_One_Line;

#[path = "Report/Report_Record_Round_Trips_And_Refuses_Malformed_Lines.rs"]
pub mod Report_Record_Round_Trips_And_Refuses_Malformed_Lines;
