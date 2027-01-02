//! # Store::Foundation::Vocabulary::IPC::Local_Transcription: the `localTranscription` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `Local_Transcription` IPC namespace category;
//!   each leaf holds one nameless `Const` naming its exact wire string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

pub mod Get_Model_Status;
pub mod Import_Model;
pub mod Start;
pub mod Push_Audio;
pub mod Stop;
pub mod Cancel;
