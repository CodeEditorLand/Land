//! # Query::Artefact: the published artefacts, as tracked queries
//!
//! ## Contract
//!
//! - `All` MUST sort captured artefacts by `(Element, Kind)` once; the
//!   by-element-and-kind query MUST answer from the same capture.
//! - A second order or a re-shaped key MUST be refused: the row is
//!   `Publish::Published`.
//!
//! ## Limits
//!
//! - The capture is the input; answers are memoised against it.
//! - No sorting per caller.

#[path = "Artefact/All.rs"]
pub mod All;

#[path = "Artefact/One.rs"]
pub mod One;

use crate::Runtime::Publish::Published::PublishPublished as Published;
