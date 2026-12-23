// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Furkan Köykıran

//! Typed tool registry for the template MCP server.

use std::sync::Arc;

use serde_json::{Map, Value, json};
use vertical_core::{
    Badge, KeyValueEntry, LogLevel, LogLine, PanelAction, PanelSnapshot, StatusItem, Tone,
};

use crate::server::VerticalServer;
use crate::{SERVER_NAME, SERVER_VERSION};

/// Static description and handler of one MCP tool.
#[derive(Clone)]
pub struct ToolSpec {
    /// Unique tool name.
    pub name: &'static str,
    /// Model-facing description.
    pub description: &'static str,
    /// Whether the tool only reads state.
    pub read_only: bool,
    schema: fn() -> Map<String, Value>,
    handler: fn(&VerticalServer, Value) -> Result<Value, String>,
}

impl std::fmt::Debug for ToolSpec {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ToolSpec")
            .field("name", &self.name)
            .field("read_only", &self.read_only)
            .finish()
    }
}

impl ToolSpec {
    /// Build the JSON Schema object for this tool.
    #[must_use]
    pub fn schema(&self) -> Map<String, Value> {
        (self.schema)()
    }

    /// Convert this spec into an `rmcp` tool definition.
    #[must_use]
    pub fn definition(&self) -> crate::Tool {
        use rmcp::model::ToolAnnotations;
        let annotations = ToolAnnotations::with_title(self.name)
            .read_only(self.read_only)
            .destructive(false)
            .idempotent(true)
            .open_world(false);
        let mut tool = crate::Tool::new(self.name, self.description, Arc::new(self.schema()));
        tool.title = Some(self.name.to_string());
        tool.annotations = Some(annotations);
        tool
    }

    /// Invoke the tool handler.
    ///
    /// # Errors
    ///
    /// Returns a model-visible error string for invalid arguments.
    pub fn call(&self, server: &VerticalServer, arguments: Value) -> Result<Value, String> {
        (self.handler)(server, arguments)
    }
}

fn panel_schema() -> Map<String, Value> {
    let value = json!({
        "type": "object",
        "properties": {
            "panel": {
                "type": "string",
                "enum": ["status", "details", "items", "activity", "actions"],
                "description": "Panel id from plugin/fcode-plugin.toml"
            }
        },
        "required": ["panel"],
        "additionalProperties": false
    });
    value.as_object().expect("object").clone()
}

fn info_schema() -> Map<String, Value> {
    let value = json!({
        "type": "object",
        "properties": {},
        "additionalProperties": false
    });
    value.as_object().expect("object").clone()
}

fn handle_panel_snapshot(server: &VerticalServer, arguments: Value) -> Result<Value, String> {
    let panel = arguments
        .get("panel")
        .and_then(Value::as_str)
        .ok_or_else(|| "missing required argument `panel`".to_string())?;
    let identity = server.identity();
    let snapshot = match panel {
        "status" => PanelSnapshot::status_ledger(
            Badge {
                label: format!("{} ready", identity.display_name),
                tone: Tone::Ok,
            },
            vec![
                StatusItem {
                    label: "Slug".to_string(),
                    value: identity.slug.clone(),
                    tone: Tone::Accent,
                },
                StatusItem {
                    label: "Accent".to_string(),
                    value: identity.accent_hex.clone(),
                    tone: Tone::Neutral,
                },
            ],
        ),
        "details" => PanelSnapshot::key_value(vec![
            KeyValueEntry {
                key: "display_name".to_string(),
                value: identity.display_name.clone(),
            },
            KeyValueEntry {
                key: "playful_name".to_string(),
                value: identity.playful_name.clone(),
            },
            KeyValueEntry {
                key: "server".to_string(),
                value: SERVER_NAME.to_string(),
            },
            KeyValueEntry {
                key: "version".to_string(),
                value: SERVER_VERSION.to_string(),
            },
        ]),
        "items" => PanelSnapshot::table(
            vec!["Key".to_string(), "Value".to_string()],
            vec![vec!["slug".to_string(), identity.slug.clone()]],
            "No entries",
        ),
        "activity" => PanelSnapshot::log_stream(vec![LogLine {
            ts: jiff::Timestamp::now().to_string(),
            level: LogLevel::Info,
            text: format!("{SERVER_NAME} {SERVER_VERSION} ready"),
        }]),
        "actions" => PanelSnapshot::action_bar(vec![PanelAction {
            id: "info".to_string(),
            label: "Show Identity".to_string(),
            command: "vertical-status".to_string(),
            args: Vec::new(),
        }]),
        other => return Err(format!("unknown panel `{other}`")),
    };
    let encoded = snapshot
        .to_json_string_bounded()
        .map_err(|e| e.to_string())?;
    serde_json::from_str(&encoded).map_err(|error| error.to_string())
}

fn handle_info(server: &VerticalServer, _arguments: Value) -> Result<Value, String> {
    let identity = server.identity();
    serde_json::to_value(json!({
        "slug": identity.slug,
        "display_name": identity.display_name,
        "playful_name": identity.playful_name,
        "accent_hex": identity.accent_hex,
        "accent_ink_dark": identity.accent_ink_dark,
        "accent_ink_light": identity.accent_ink_light,
        "server": SERVER_NAME,
        "version": SERVER_VERSION,
    }))
    .map_err(|error| error.to_string())
}

/// Full registry in stable registration order.
#[must_use]
pub fn tool_specs() -> Vec<ToolSpec> {
    vec![
        ToolSpec {
            name: "panel_snapshot",
            description: "Return one declarative fcode UI panel snapshot using the shared schema v1 wire contract.",
            read_only: true,
            schema: panel_schema,
            handler: handle_panel_snapshot,
        },
        ToolSpec {
            name: "vertical_info",
            description: "Return vertical identity metadata, server name and version.",
            read_only: true,
            schema: info_schema,
            handler: handle_info,
        },
    ]
}
