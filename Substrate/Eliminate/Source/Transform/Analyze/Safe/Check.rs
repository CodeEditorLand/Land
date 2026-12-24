//! # Eliminate::Transform::Analyze::Safe::Check: the free-name and quietness checks

#[path = "Check/FreeNames.rs"]
pub(in crate::Transform::Analyze::Safe) mod FreeNames;

#[path = "Check/MentionCheck.rs"]
pub(in crate::Transform::Analyze::Safe) mod MentionCheck;

#[path = "Check/Mentions.rs"]
pub(in crate::Transform::Analyze::Safe) mod Mentions;

#[path = "Check/QuietCheck.rs"]
pub(in crate::Transform::Analyze::Safe) mod QuietCheck;
