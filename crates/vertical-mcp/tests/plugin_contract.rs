// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Furkan Köykıran

//! Contract test for the template `fcode-plugin.toml` v2 Vertical Pack.
//!
//! Mirrors the fcode v1.0.6 host allowlists and runtime panel rules so a
//! hydrated vertical either loads cleanly or fails this test immediately.

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::Value;
use toml::Value as Toml;

const PLUGIN_TOML: &str = include_str!("../../../plugin/fcode-plugin.toml");

const ALLOWED_CAPABILITIES: &[&str] = &[
    "process",
    "files",
    "network",
    "tools.register",
    "commands.register",
    "middleware.tool",
    "ui.settings",
    "ui.panels",
    "vertical.mode",
    "automation.trigger",
    "mcp.bridge",
];
const ALLOWED_SLOTS: &[&str] = &["sidebar", "inspector", "topbar_badge", "workbench_tab"];
const ALLOWED_KINDS: &[&str] = &[
    "status_ledger",
    "key_value",
    "table",
    "log_stream",
    "action_bar",
];
const ALLOWED_REFRESH_ON: &[&str] = &["session_start", "turn_end", "manual"];
const ALLOWED_PERMISSION_PROFILES: &[&str] = &["ask", "plan", "auto-edit", "swarm-auto"];

fn array<'a>(value: &'a Toml, key: &str, context: &str) -> &'a Vec<Toml> {
    value
        .get(key)
        .and_then(Toml::as_array)
        .unwrap_or_else(|| panic!("{context}: missing array `{key}`"))
}

fn text<'a>(value: &'a Toml, key: &str, context: &str) -> &'a str {
    value
        .get(key)
        .and_then(Toml::as_str)
        .unwrap_or_else(|| panic!("{context}: missing string `{key}`"))
}

fn bare_executable(name: &str) -> bool {
    !name.is_empty() && !name.contains('/') && !name.contains('\\') && !name.contains("..")
}

fn valid_symbol(value: &str, max: usize) -> bool {
    !value.is_empty()
        && value.len() <= max
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
}

fn valid_hex_colour(value: &str) -> bool {
    value.len() == 7
        && value.starts_with('#')
        && value[1..].bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn srgb_channel(value: u8) -> f64 {
    let srgb = f64::from(value) / 255.0;
    if srgb <= 0.04045 {
        srgb / 12.92
    } else {
        ((srgb + 0.055) / 1.055).powf(2.4)
    }
}

fn hex_byte(colour: &str, start: usize) -> u8 {
    u8::from_str_radix(&colour[start..start + 2], 16).expect("valid hex colour")
}

fn luminance(colour: &str) -> f64 {
    0.2126 * srgb_channel(hex_byte(colour, 1))
        + 0.7152 * srgb_channel(hex_byte(colour, 3))
        + 0.0722 * srgb_channel(hex_byte(colour, 5))
}

fn contrast(first: &str, second: &str) -> f64 {
    let (high, low) = if luminance(first) >= luminance(second) {
        (luminance(first), luminance(second))
    } else {
        (luminance(second), luminance(first))
    };
    (high + 0.05) / (low + 0.05)
}

#[test]
fn template_manifest_satisfies_fcode_host_v2_contract() {
    let manifest: Toml = toml::from_str(PLUGIN_TOML).expect("plugin manifest parses");
    let plugin_name = text(&manifest, "name", "root");
    assert!(valid_symbol(plugin_name, 48));
    let capabilities: BTreeSet<&str> = array(&manifest, "capabilities", "root")
        .iter()
        .filter_map(Toml::as_str)
        .collect();
    for capability in &capabilities {
        assert!(
            ALLOWED_CAPABILITIES.contains(capability),
            "unknown capability {capability}"
        );
    }
    for required in [
        "commands.register",
        "process",
        "ui.panels",
        "vertical.mode",
        "mcp.bridge",
        "tools.register",
        "middleware.tool",
    ] {
        assert!(
            capabilities.contains(required),
            "missing capability {required}"
        );
    }

    let vertical = manifest
        .get("vertical")
        .filter(|entry| entry.is_table())
        .expect("vertical table");
    assert_eq!(text(vertical, "id", "vertical"), plugin_name);
    assert!(!text(vertical, "display_name", "vertical").trim().is_empty());
    assert!(text(vertical, "playful_name", "vertical").starts_with("f*ck"));
    let accent_hex = text(vertical, "accent_hex", "vertical");
    let accent_ink_dark = text(vertical, "accent_ink_dark", "vertical");
    let accent_ink_light = text(vertical, "accent_ink_light", "vertical");
    assert!(valid_hex_colour(accent_hex));
    assert!(valid_hex_colour(accent_ink_dark));
    assert!(valid_hex_colour(accent_ink_light));
    // Default template brand is Steel Slate, never the banned violet.
    assert_eq!(accent_hex, "#64748B");
    assert_eq!(accent_ink_dark, "#94A3B8");
    assert_eq!(accent_ink_light, "#475569");
    // WCAG AA contrast on Obsidian Dark and Bone Light surfaces.
    assert!(contrast(accent_ink_dark, "#090D12") >= 4.5);
    assert!(contrast(accent_ink_light, "#F4F5F7") >= 4.5);
    let default_mode = text(vertical, "default_mode", "vertical");
    let plugin_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../plugin");
    assert!(
        plugin_dir
            .join(text(vertical, "system_prompt_file", "vertical"))
            .is_file()
    );

    let modes = array(&manifest, "modes", "root");
    let mode_ids: BTreeSet<&str> = modes.iter().map(|mode| text(mode, "id", "mode")).collect();
    assert!(mode_ids.contains(default_mode));
    for mode in modes {
        let id = text(mode, "id", "mode");
        assert!(valid_symbol(id, 48));
        let slash = text(mode, "slash_command", id);
        assert!(
            slash.starts_with('/') && valid_symbol(&slash[1..], 48),
            "{slash}"
        );
        let profile = text(mode, "permission_profile", id);
        assert!(ALLOWED_PERMISSION_PROFILES.contains(&profile), "{profile}");
        assert!(!text(mode, "system_prompt_append", id).is_empty());
        for capability in array(mode, "required_capabilities", id) {
            let capability = capability.as_str().expect("capability");
            assert!(ALLOWED_CAPABILITIES.contains(&capability), "{capability}");
            assert!(
                capabilities.contains(capability),
                "{id}: required capability {capability} is not declared in top-level capabilities"
            );
        }
    }

    let commands = array(&manifest, "commands", "root");
    let mut command_names = BTreeSet::new();
    for command in commands {
        let name = text(command, "name", "command");
        assert!(valid_symbol(name, 48));
        assert!(command_names.insert(name), "duplicate command {name}");
        let executable = text(command, "executable", name);
        assert!(bare_executable(executable), "{executable}");
        assert!(!array(command, "args", name).is_empty());
    }

    for tool in array(&manifest, "tools", "root") {
        let name = text(tool, "name", "tool");
        assert!(bare_executable(text(tool, "executable", name)));
        let parameters = tool
            .get("parameters")
            .and_then(Toml::as_table)
            .expect("tool parameters");
        assert_eq!(
            parameters.get("type").and_then(Toml::as_str),
            Some("object")
        );
        assert_eq!(
            parameters
                .get("additionalProperties")
                .and_then(Toml::as_bool),
            Some(false)
        );
    }
    for middleware in array(&manifest, "middlewares", "root") {
        assert_eq!(text(middleware, "hook", "middleware"), "pre_tool");
        assert_eq!(text(middleware, "action", "middleware"), "annotate");
        assert!(!text(middleware, "message", "middleware").is_empty());
    }
    let bridges = array(&manifest, "mcp_bridges", "root");
    assert!(!bridges.is_empty());
    for bridge in bridges {
        assert_eq!(text(bridge, "name", "bridge"), plugin_name);
        assert!(bare_executable(text(bridge, "command", "bridge")));
    }

    let panels = array(&manifest, "ui_panels", "root");
    assert_eq!(panels.len(), 5);
    let mut panel_ids = BTreeSet::new();
    for panel in panels {
        let id = text(panel, "id", "panel");
        assert!(valid_symbol(id, 48));
        assert!(panel_ids.insert(id), "duplicate panel {id}");
        assert!(!text(panel, "title", id).trim().is_empty());
        let slot = text(panel, "slot", id);
        assert!(ALLOWED_SLOTS.contains(&slot), "{id}: {slot}");
        let kind = text(panel, "kind", id);
        assert!(ALLOWED_KINDS.contains(&kind), "{id}: {kind}");
        let refresh_on = text(panel, "refresh_on", id);
        assert!(
            ALLOWED_REFRESH_ON.contains(&refresh_on),
            "{id}: {refresh_on}"
        );
        let source_command = panel.get("source_command").and_then(Toml::as_str);
        let source_mcp_tool = panel.get("source_mcp_tool").and_then(Toml::as_str);
        assert!(
            !(source_command.is_some() && source_mcp_tool.is_some()),
            "{id}: must declare only one source"
        );
        if let Some(command_name) = source_command {
            assert!(
                command_names.contains(command_name),
                "{id}: undeclared {command_name}"
            );
            let command = commands
                .iter()
                .find(|command| text(command, "name", "command") == command_name)
                .expect("declared command");
            let args: Vec<&str> = array(command, "args", command_name)
                .iter()
                .filter_map(Toml::as_str)
                .collect();
            assert_eq!(
                args,
                vec!["--print-panel", id],
                "{id}: command args must target the panel"
            );
        } else {
            assert_eq!(
                kind, "action_bar",
                "{id}: only action_bar may omit a source"
            );
        }
        let no_actions = Vec::new();
        let actions = panel
            .get("actions")
            .and_then(Toml::as_array)
            .unwrap_or(&no_actions);
        if kind == "action_bar" {
            assert!(!actions.is_empty(), "{id}: action_bar needs actions");
        }
        for action in actions {
            let action_id = text(action, "id", id);
            assert!(valid_symbol(action_id, 48));
            assert!(!text(action, "label", id).trim().is_empty());
            let command = text(action, "command", id);
            assert!(
                command_names.contains(command.trim().trim_start_matches('/')),
                "{id}: action command {command} must be declared"
            );
        }
    }

    // Panel ids match the panel_snapshot schema enum.
    let spec = vertical_mcp::tool_specs()
        .into_iter()
        .find(|spec| spec.name == "panel_snapshot")
        .expect("panel_snapshot tool");
    let schema: Value = serde_json::to_value(spec.schema()).expect("schema json");
    let enum_values: Vec<String> = schema["properties"]["panel"]["enum"]
        .as_array()
        .expect("enum")
        .iter()
        .filter_map(Value::as_str)
        .map(ToString::to_string)
        .collect();
    let ids: Vec<String> = panel_ids.iter().map(ToString::to_string).collect();
    let mut sorted_enum = enum_values.clone();
    sorted_enum.sort();
    assert_eq!(ids, sorted_enum);
}
