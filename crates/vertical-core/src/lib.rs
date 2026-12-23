// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Furkan Köykıran

//! Shared core contracts for ftooling vertical packs.
//!
//! Every vertical built from the template shares two things with `fcode`:
//! the identity metadata declared in `fcode-plugin.toml`, and the declarative
//! UI panel wire contract documented in `docs/PANEL_JSON_CONTRACT.md`.

pub mod identity;
pub mod panel;

pub use identity::{IdentityError, VerticalIdentity};
pub use panel::{
    ActionBar, Badge, KeyValueEntry, KeyValuePanel, LogLevel, LogLine, LogStreamPanel,
    MAX_PANEL_BYTES, PANEL_SCHEMA_VERSION, PanelAction, PanelError, PanelSnapshot, StatusItem,
    StatusLedgerPanel, TablePanel, Tone,
};

/// Crate identifier used by diagnostics.
pub const CRATE_NAME: &str = "vertical-core";
