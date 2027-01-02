//! # Hosted::Platform::Process::Test::Classify_Accepts_Only_A_Verified_Older_Owner: classify accepts only a verified older owner

#[test]
fn Fn() {
	assert_eq!(
		Classify(&Observed_Stale(), &Expected_Node(), 100, true),
		Verdict::Stale
	);

	assert!(Verdict::Stale.Is_Stale());

	assert_eq!(Verdict::Stale.Label(), "Stale");
}

use crate::Platform::Process::Verify::Classify::Fn as Classify;
use crate::Platform::Process::Verify::Verdict::Enum as Verdict;

use super::Expected_Node::Fn as Expected_Node;
use super::Observed_Stale::Fn as Observed_Stale;
