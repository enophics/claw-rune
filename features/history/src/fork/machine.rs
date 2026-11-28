//! Thin adapter binding `claw_runtime::machines::fork` to [`crate::rewind::SavedDraft`].

use crate::rewind::SavedDraft;

pub use claw_runtime::machines::fork::{Surface, TIMEOUT_SECS};

pub type State = claw_runtime::machines::fork::State<SavedDraft>;
pub type Fork = claw_runtime::machines::fork::Fork<SavedDraft>;
pub type Event = claw_runtime::machines::fork::Event<SavedDraft>;
pub type Effect = claw_runtime::machines::fork::Effect<SavedDraft>;
