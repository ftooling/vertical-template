// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Furkan Köykıran

//! Schema-lock verification test for the template MCP server.

use serde_json::Value;
use vertical_mcp::{
    SCHEMA_LOCK_JSON, SchemaLockFile, VerticalServer, render_lock,
    schema_lock::validate_schema_lock, tool_specs,
};

#[test]
fn checked_in_schema_lock_matches_registry() {
    let lock = SchemaLockFile::embedded().expect("embedded lock parses");
    let specs = tool_specs();
    validate_schema_lock(&specs, &lock).expect("checked-in lock must match every tool schema");
    assert_eq!(
        render_lock(&specs).trim_end(),
        SCHEMA_LOCK_JSON.trim_end(),
        "regenerate schema-lock.json with --print-schema-lock and review the diff"
    );
}

#[test]
fn every_tool_schema_is_an_object_and_server_validates() {
    let server = VerticalServer::new();
    server.validate().expect("server validates");
    for spec in tool_specs() {
        let schema = spec.schema();
        assert_eq!(
            schema.get("type").and_then(Value::as_str),
            Some("object"),
            "{}",
            spec.name
        );
        let definition = spec.definition();
        assert!(definition.description.is_some());
    }
}
