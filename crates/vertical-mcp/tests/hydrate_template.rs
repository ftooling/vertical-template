// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Furkan Köykıran

//! Proves that `scripts/init-vertical.py` hydrates a clean new vertical.

use std::path::Path;
use std::process::Command;

fn python_command() -> Command {
    for candidate in ["python3", "python"] {
        if Command::new(candidate)
            .arg("--version")
            .output()
            .is_ok_and(|output| output.status.success())
        {
            return Command::new(candidate);
        }
    }
    Command::new("python3")
}

#[test]
fn hydration_scaffolds_a_clean_vertical() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("template root");
    let script = root.join("scripts/init-vertical.py");
    if !script.exists() {
        // Hydrated verticals do not ship the hydrator.
        return;
    }
    let temp = tempfile::tempdir().expect("tempdir");
    let dest = temp.path().join("acme");
    let output = python_command()
        .arg(&script)
        .args([
            "--slug",
            "acme",
            "--playful",
            "f*ckacme",
            "--accent",
            "#84CC16",
            "--display-name",
            "acme",
            "--tagline",
            "Acme vertical pack",
            "--dest",
        ])
        .arg(&dest)
        .output()
        .expect("run init-vertical.py");
    assert!(
        output.status.success(),
        "init-vertical.py failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    assert!(dest.join("crates/acme-core/src/lib.rs").is_file());
    assert!(dest.join("crates/acme-mcp/src/main.rs").is_file());
    assert!(dest.join("plugin/fcode-plugin.toml").is_file());
    assert!(dest.join(".github/workflows/ci.yml").is_file());
    assert!(dest.join(".gitattributes").is_file());
    let lock_bytes = std::fs::read(dest.join("crates/acme-mcp/schema-lock.json")).expect("lock");
    assert!(
        !lock_bytes.contains(&b'\r'),
        "hydrated schema-lock.json must keep LF line endings"
    );
    assert!(!dest.join("crates/vertical-core").exists());
    assert!(!dest.join("crates/vertical-mcp").exists());
    assert!(!dest.join("scripts/init-vertical.py").exists());

    let plugin = std::fs::read_to_string(dest.join("plugin/fcode-plugin.toml")).expect("plugin");
    assert!(plugin.contains("name = \"acme\""), "{plugin}");
    assert!(plugin.contains("id = \"acme\""), "{plugin}");
    assert!(plugin.contains("playful_name = \"f*ckacme\""), "{plugin}");
    assert!(plugin.contains("accent_hex = \"#84CC16\""), "{plugin}");
    assert!(plugin.contains("command = \"acme-mcp\""), "{plugin}");
    assert!(plugin.contains("\"ui.panels\""), "{plugin}");
    assert!(plugin.contains("permission_profile = \"plan\""), "{plugin}");
    assert!(
        plugin.contains("source_command = \"acme-panel-status\""),
        "{plugin}"
    );
    assert!(
        plugin.contains("refresh_on = \"session_start\""),
        "{plugin}"
    );
    assert!(plugin.contains("command = \"acme-status\""), "{plugin}");
    assert!(!plugin.contains("source_mcp_tool"), "{plugin}");
    let ci = std::fs::read_to_string(dest.join(".github/workflows/ci.yml")).expect("ci");
    assert!(!ci.contains("test_init_vertical.py"), "{ci}");
    let justfile = std::fs::read_to_string(dest.join("justfile")).expect("justfile");
    assert!(!justfile.contains("test-scripts"), "{justfile}");
    assert!(
        justfile.contains("check: fmt-check clippy test hygiene"),
        "{justfile}"
    );
    let readme = std::fs::read_to_string(dest.join("README.md")).expect("readme");
    assert!(
        !readme.contains("scripts/test_init_vertical.py"),
        "{readme}"
    );
    let server_lib = std::fs::read_to_string(dest.join("crates/acme-mcp/src/lib.rs")).expect("lib");
    assert!(server_lib.contains("AcmeServer"), "{server_lib}");

    let metadata = Command::new("cargo")
        .args([
            "metadata",
            "--no-deps",
            "--format-version",
            "1",
            "--manifest-path",
        ])
        .arg(dest.join("Cargo.toml"))
        .output()
        .expect("cargo metadata");
    assert!(
        metadata.status.success(),
        "cargo metadata failed: {}",
        String::from_utf8_lossy(&metadata.stderr)
    );
    let value: serde_json::Value = serde_json::from_slice(&metadata.stdout).expect("metadata json");
    let names: Vec<&str> = value["packages"]
        .as_array()
        .expect("packages")
        .iter()
        .filter_map(|package| package["name"].as_str())
        .collect();
    assert!(names.contains(&"acme-core"), "names: {names:?}");
    assert!(names.contains(&"acme-mcp"), "names: {names:?}");

    let probe = Command::new("cargo")
        .args(["fmt", "--version"])
        .output()
        .expect("cargo fmt probe");
    if probe.status.success() {
        let fmt = Command::new("cargo")
            .args(["fmt", "--all", "--", "--check"])
            .current_dir(&dest)
            .output()
            .expect("cargo fmt check");
        assert!(
            fmt.status.success(),
            "hydrated repo is not rustfmt clean:\n{}{}",
            String::from_utf8_lossy(&fmt.stdout),
            String::from_utf8_lossy(&fmt.stderr)
        );
    }
}
