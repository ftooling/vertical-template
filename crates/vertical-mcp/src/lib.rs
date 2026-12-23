// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Furkan Köykıran

//! Minimal but complete MCP server scaffold for an ftooling vertical pack.
//!
//! The server speaks MCP over stdio through `rmcp`, exposes two typed tools
//! (`panel_snapshot` and the vertical info tool), and refuses to start when
//! the checked-in SHA-256 `schema-lock.json` no longer matches the registry.

pub mod schema_lock;
pub mod server;
pub mod tools;

pub use rmcp::model::Tool;
pub use rmcp::service::{QuitReason, RunningService};
pub use schema_lock::{SCHEMA_LOCK_JSON, SchemaLockFile, render_lock, schema_sha256};
pub use server::{VerticalServer, serve_stdio};
pub use tools::{ToolSpec, tool_specs};

/// Server implementation name advertised during MCP `initialize`.
pub const SERVER_NAME: &str = "vertical-mcp";
/// Human readable product name used by the template scaffold.
pub const DISPLAY_NAME: &str = "Vertical";
/// Playful wordmark used by the template scaffold.
pub const PLAYFUL_NAME: &str = "f*ckvertical";
/// Server version advertised during MCP `initialize`.
pub const SERVER_VERSION: &str = env!("CARGO_PKG_VERSION");
/// Usage instructions advertised during MCP `initialize`.
pub const SERVER_INSTRUCTIONS: &str = "Minimal vertical pack MCP server. Call panel_snapshot with a panel id from plugin/fcode-plugin.toml to render declarative fcode UI panels, or call the vertical info tool to inspect identity metadata.";

/// Package identifier for diagnostics.
pub const CRATE_NAME: &str = "vertical-mcp";
