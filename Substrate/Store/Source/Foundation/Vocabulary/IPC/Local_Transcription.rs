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

#[path = "Local_Transcription/Get_Model_Status.rs"]
pub mod Get_Model_Status;

#[path = "Local_Transcription/Import_Model.rs"]
pub mod Import_Model;

#[path = "Local_Transcription/Start.rs"]
pub mod Start;

#[path = "Local_Transcription/Push_Audio.rs"]
pub mod Push_Audio;

#[path = "Local_Transcription/Stop.rs"]
pub mod Stop;

#[path = "Local_Transcription/Cancel.rs"]
pub mod Cancel;
