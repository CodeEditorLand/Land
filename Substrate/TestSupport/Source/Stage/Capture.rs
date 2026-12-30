//! # TestSupport::Stage::Capture: capture Hosted stage records in one test binary
//!
//! ## Contract
//!
//! - `Guard::Install() -> Guard`: installs a `Hosted::Stage::Sink` that appends
//!   every emitted `Record` to the process-wide capture list and restores the
//!   previous sink when the guard drops.
//! - `All::Fn() -> Vec<Record>`: clones every captured record in capture order.
//! - `Clear::Fn()`: empties the capture list.
//! - `Last::Fn(<Stage>) -> Record`: clones the most recent captured record whose
//!   `Stage` matches, panicking when absent.
//!
//! ## Limits
//!
//! - One capture list per test binary; callers serialize with
//!   `TestSupport::Serial::Fn`.

#[path = "Capture/All.rs"]
pub mod All;

#[path = "Capture/Clear.rs"]
pub mod Clear;

#[path = "Capture/Guard.rs"]
pub mod Guard;

#[path = "Capture/Last.rs"]
pub mod Last;

static CAPTURED:Mutex<Vec<Record>> = Mutex::new(Vec::new());

fn Capture(Record:&Record) {
	CAPTURED
		.lock()
		.unwrap_or_else(|Each| Each.into_inner())
		.push(Record.clone());
}

use std::sync::Mutex;

use Hosted::Stage::Record;