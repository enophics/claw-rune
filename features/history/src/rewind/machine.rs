//! Thin adapter binding `claw_runtime::machines::rewind` to [`SavedDraft`].

use super::SavedDraft;

pub use claw_runtime::machines::rewind::{DOUBT_SECS, TIMEOUT_SECS};

pub type Rollback = claw_runtime::machines::rewind::Rollback<SavedDraft>;
pub type Operation = claw_runtime::machines::rewind::Operation<SavedDraft>;
pub type Doubt = claw_runtime::machines::rewind::Doubt<SavedDraft>;
pub type State = claw_runtime::machines::rewind::State<SavedDraft>;
pub type SessionRevert = claw_runtime::machines::rewind::SessionRevert<SavedDraft>;
pub type Event = claw_runtime::machines::rewind::Event<SavedDraft>;
pub type Effect = claw_runtime::machines::rewind::Effect<SavedDraft>;
