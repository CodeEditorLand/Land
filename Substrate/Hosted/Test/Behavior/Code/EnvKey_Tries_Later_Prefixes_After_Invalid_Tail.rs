//! # Hosted::Test::Behavior::Code::EnvKey_Tries_Later_Prefixes_After_Invalid_Tail: env-key prefix fallback
//!
//! ## Contract
//!
//! - `Code::EnvKey::Fn` MUST try every prefix when an earlier prefix matches
//!   but its tail is invalid.

/// `Code::EnvKey::Fn` tries every prefix when an earlier prefix matches but
/// its tail is invalid.
#[test]
fn Fn() {

	assert!(Code::EnvKey::Fn("API_X", &["API", "API_"]));

	assert!(!Code::EnvKey::Fn("API_", &["API", "API_"]));

	assert!(Code::EnvKey::Fn("API_1", &["API", "API_"]));
}

use Hosted::Code;
