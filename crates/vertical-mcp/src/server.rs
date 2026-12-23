// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Furkan Köykıran

//! `rmcp` server implementation for the template vertical.

use std::sync::Arc;

use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ErrorCode, Implementation,
    ListToolsResult, PaginatedRequestParams, ServerCapabilities, ServerConfig,
};
use rmcp::service::RequestContext;
use rmcp::{ErrorData as McpError, RoleServer, ServerHandler, ServiceExt};
use serde_json::{Map, Value};
use vertical_core::VerticalIdentity;

use crate::schema_lock::{SchemaLockFile, validate_schema_lock};
use crate::tools::{ToolSpec, tool_specs};
use crate::{DISPLAY_NAME, PLAYFUL_NAME, SERVER_INSTRUCTIONS, SERVER_NAME, SERVER_VERSION};

/// Minimal vertical MCP server state.
#[derive(Debug, Clone)]
pub struct VerticalServer {
    identity: VerticalIdentity,
    specs: Arc<Vec<ToolSpec>>,
}

impl VerticalServer {
    /// Create the template server with default identity metadata.
    #[must_use]
    pub fn new() -> Self {
        Self::with_identity(VerticalIdentity {
            slug: "vertical".to_string(),
            display_name: DISPLAY_NAME.to_string(),
            playful_name: PLAYFUL_NAME.to_string(),
            accent_hex: "#64748B".to_string(),
            accent_ink_dark: "#94A3B8".to_string(),
            accent_ink_light: "#475569".to_string(),
        })
    }

    /// Create the server with explicit identity metadata.
    #[must_use]
    pub fn with_identity(identity: VerticalIdentity) -> Self {
        Self {
            identity,
            specs: Arc::new(tool_specs()),
        }
    }

    /// Identity metadata exposed through tools and panel snapshots.
    #[must_use]
    pub fn identity(&self) -> &VerticalIdentity {
        &self.identity
    }

    /// Registered tool names in registration order.
    #[must_use]
    pub fn tool_names(&self) -> Vec<&'static str> {
        self.specs.iter().map(|spec| spec.name).collect()
    }

    /// Validate identity and the SHA-256 schema lock before serving traffic.
    ///
    /// # Errors
    ///
    /// Returns an error string when identity metadata is invalid or a tool
    /// schema no longer matches `schema-lock.json`.
    pub fn validate(&self) -> Result<(), String> {
        self.identity
            .validate()
            .map_err(|error| error.to_string())?;
        let lock = SchemaLockFile::embedded()?;
        validate_schema_lock(&self.specs, &lock)
    }

    fn spec(&self, name: &str) -> Option<&ToolSpec> {
        self.specs.iter().find(|spec| spec.name == name)
    }
}

impl Default for VerticalServer {
    fn default() -> Self {
        Self::new()
    }
}

impl ServerHandler for VerticalServer {
    fn get_info(&self) -> ServerConfig {
        let capabilities = ServerCapabilities::builder().enable_tools().build();
        let server_info = Implementation::new(SERVER_NAME, SERVER_VERSION);
        ServerConfig::new(capabilities)
            .with_server_info(server_info)
            .with_instructions(SERVER_INSTRUCTIONS)
    }

    async fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, McpError> {
        let tools = self.specs.iter().map(ToolSpec::definition).collect();
        Ok(ListToolsResult::with_all_items(tools))
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, McpError> {
        let Some(spec) = self.spec(&request.name) else {
            return Err(McpError::new(
                ErrorCode::METHOD_NOT_FOUND,
                format!("unknown tool `{}`", request.name),
                None,
            ));
        };
        let spec = spec.clone();
        let tool_name = spec.name;
        let arguments = request
            .arguments
            .map(Value::Object)
            .unwrap_or_else(|| Value::Object(Map::new()));
        let server = self.clone();
        let result = tokio::task::spawn_blocking(move || spec.call(&server, arguments))
            .await
            .map_err(|error| {
                McpError::internal_error(format!("tool task failed: {error}"), None)
            })?;
        match result {
            Ok(value) => Ok(CallToolResult::structured(value).into()),
            Err(message) => Ok(CallToolResult::structured_error(serde_json::json!({
                "error": message,
                "tool": tool_name,
            }))
            .into()),
        }
    }
}

/// Serve MCP over process stdin/stdout until the peer closes the pipe.
///
/// # Errors
///
/// Returns an error string when validation or the transport fails.
pub async fn serve_stdio(server: VerticalServer) -> Result<(), String> {
    server.validate()?;
    let running = server
        .serve(rmcp::transport::stdio())
        .await
        .map_err(|error| format!("transport initialization failed: {error}"))?;
    running
        .waiting()
        .await
        .map_err(|error| format!("transport ended: {error}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_server_validates_and_lists_tools() {
        let server = VerticalServer::new();
        server.validate().expect("valid server");
        assert_eq!(server.tool_names(), vec!["panel_snapshot", "vertical_info"]);
    }

    #[test]
    fn panel_snapshot_returns_bounded_json() {
        let server = VerticalServer::new();
        let spec = server.spec("panel_snapshot").expect("spec");
        for panel in ["status", "details", "items", "activity", "actions"] {
            let value = spec
                .call(&server, serde_json::json!({ "panel": panel }))
                .expect("panel");
            assert!(value.get("kind").is_some(), "panel {panel}");
        }
        assert!(
            spec.call(&server, serde_json::json!({ "panel": "nope" }))
                .is_err()
        );
    }
}
