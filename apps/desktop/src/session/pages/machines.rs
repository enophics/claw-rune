//! Thin adapter binding `claw_runtime::machines::pages` to the desktop [`crate::Route`].

pub use claw_runtime::machines::pages::{
    BRIDGE, Bridge, BridgeEffect, BridgeEvent, HOLD, Histories, History, HistoryEffect, HistoryEvent, Key, LATEST, OpenEvent, Stall,
};

pub type Opening = claw_runtime::machines::pages::Opening<crate::Route>;
