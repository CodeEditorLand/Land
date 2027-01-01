//! # Identity::Domain: the relations of one captured domain
//!
//! ## Contract
//!
//! - `Schema index:` declares `Name` and `Question`; owns no definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Name` owns the domain string and
//!   `Question` owns the closed question set.
//! - Does not hold the coverage value; `Coverage::IdentityCoverageEnum` owns
//!   it.

pub mod Name;

pub mod Question;
