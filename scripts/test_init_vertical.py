#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Furkan Köykıran
"""Unit test: hydrating the template produces a clean, parseable vertical."""

from __future__ import annotations

import codecs
import json
import shutil
import subprocess
import sys
import tempfile
import tomllib
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SCRIPT = ROOT / "scripts" / "init-vertical.py"


BINARY_SUFFIXES = {
    ".bin", ".db", ".gz", ".ico", ".jpg", ".jpeg", ".png", ".pdf",
    ".sqlite", ".sqlite3", ".webp", ".woff", ".woff2", ".zip",
}
ALWAYS_TEXT_NAMES = {"LICENSE", ".gitattributes"}


def _is_binary(data: bytes) -> bool:
    if b"\x00" in data:
        return True
    try:
        codecs.getincrementaldecoder("utf-8")().decode(data)
    except UnicodeDecodeError:
        return True
    return False


def lf_violations(root: Path) -> list[str]:
    """Return files containing CR bytes, skipping binary files copied verbatim."""
    violations = []
    for path in sorted(root.rglob("*")):
        if not path.is_file():
            continue
        data = path.read_bytes()
        if path.name not in ALWAYS_TEXT_NAMES and (
            path.suffix.lower() in BINARY_SUFFIXES or _is_binary(data)
        ):
            continue
        if b"\r" in data:
            violations.append(str(path))
    return violations


def contrast(first: str, second: str) -> float:
    def channel(value: int) -> float:
        srgb = value / 255.0
        return srgb / 12.92 if srgb <= 0.04045 else ((srgb + 0.055) / 1.055) ** 2.4

    def luminance(colour: str) -> float:
        raw = colour.lstrip("#")
        return (
            0.2126 * channel(int(raw[0:2], 16))
            + 0.7152 * channel(int(raw[2:4], 16))
            + 0.0722 * channel(int(raw[4:6], 16))
        )

    high, low = sorted((luminance(first), luminance(second)), reverse=True)
    return (high + 0.05) / (low + 0.05)


class HydrateTemplateTest(unittest.TestCase):
    def test_template_default_accent_is_accessible_steel_slate(self) -> None:
        plugin = tomllib.loads((ROOT / "plugin" / "fcode-plugin.toml").read_text(encoding="utf-8"))
        vertical = plugin["vertical"]
        self.assertEqual(vertical["accent_hex"], "#64748B")
        self.assertEqual(vertical["accent_ink_dark"], "#94A3B8")
        self.assertEqual(vertical["accent_ink_light"], "#475569")
        self.assertGreaterEqual(contrast(vertical["accent_ink_dark"], "#090D12"), 4.5)
        self.assertGreaterEqual(contrast(vertical["accent_ink_light"], "#F4F5F7"), 4.5)
        for mode in plugin["modes"]:
            for capability in mode["required_capabilities"]:
                self.assertIn(capability, plugin["capabilities"])

    def test_hydrates_acme_in_seconds(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            dest = Path(tmp) / "acme"
            completed = subprocess.run(
                [
                    sys.executable,
                    str(SCRIPT),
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
                    str(dest),
                ],
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(completed.returncode, 0, completed.stderr)

            self.assertTrue((dest / "crates" / "acme-core" / "src" / "lib.rs").is_file())
            self.assertTrue((dest / "crates" / "acme-mcp" / "src" / "main.rs").is_file())
            self.assertFalse((dest / "crates" / "vertical-core").exists())
            self.assertFalse((dest / "crates" / "vertical-mcp").exists())
            self.assertFalse((dest / "scripts" / "init-vertical.py").exists())
            self.assertFalse((dest / "Cargo.lock").exists())

            plugin = tomllib.loads((dest / "plugin" / "fcode-plugin.toml").read_text(encoding="utf-8"))
            self.assertEqual(plugin["name"], "acme")
            self.assertEqual(plugin["schema_version"], 2)
            self.assertEqual(plugin["provide"], ["acme"])
            self.assertEqual(plugin["vertical"]["id"], "acme")
            self.assertEqual(plugin["vertical"]["display_name"], "acme")
            self.assertEqual(plugin["vertical"]["playful_name"], "f*ckacme")
            self.assertEqual(plugin["vertical"]["accent_hex"], "#84CC16")
            self.assertEqual(plugin["vertical"]["tagline"], "Acme vertical pack")
            self.assertGreaterEqual(contrast(plugin["vertical"]["accent_ink_dark"], "#090D12"), 6.0)
            self.assertGreaterEqual(contrast(plugin["vertical"]["accent_ink_light"], "#F4F5F7"), 4.5)
            self.assertEqual(plugin["mcp_bridges"][0]["command"], "acme-mcp")
            self.assertEqual(plugin["commands"][0]["name"], "acme-status")
            self.assertEqual(plugin["tools"][0]["name"], "acme_info")
            self.assertEqual(len(plugin["modes"]), 1)
            self.assertEqual(len(plugin["ui_panels"]), 5)
            self.assertIn("ui.panels", plugin["capabilities"])
            self.assertIn("vertical.mode", plugin["capabilities"])
            self.assertIn("process", plugin["capabilities"])
            mode = plugin["modes"][0]
            self.assertEqual(mode["id"], "default")
            self.assertEqual(mode["permission_profile"], "plan")
            allowed_capabilities = {
                "process", "files", "network", "tools.register", "commands.register",
                "middleware.tool", "ui.settings", "ui.panels", "vertical.mode",
                "automation.trigger", "mcp.bridge",
            }
            for capability in mode["required_capabilities"]:
                self.assertIn(capability, allowed_capabilities)
                self.assertIn(capability, plugin["capabilities"])
            command_names = {command["name"] for command in plugin["commands"]}
            self.assertIn("acme-panel-status", command_names)
            self.assertEqual(
                {panel["refresh_on"] for panel in plugin["ui_panels"]},
                {"session_start", "turn_end", "manual"},
            )
            for panel in plugin["ui_panels"]:
                self.assertIn(panel["slot"], {"sidebar", "inspector", "topbar_badge", "workbench_tab"})
                self.assertIn(
                    panel["kind"],
                    {"status_ledger", "key_value", "table", "log_stream", "action_bar"},
                )
                self.assertNotIn("source_mcp_tool", panel)
                if "source_command" in panel:
                    self.assertIn(panel["source_command"], command_names)
                else:
                    self.assertEqual(panel["kind"], "action_bar")
                    self.assertTrue(panel["actions"])
                for action in panel.get("actions", []):
                    self.assertIn(action["command"], command_names)

            ci = (dest / ".github" / "workflows" / "ci.yml").read_text(encoding="utf-8")
            self.assertNotIn("test_init_vertical.py", ci)
            justfile = (dest / "justfile").read_text(encoding="utf-8")
            self.assertNotIn("test-scripts", justfile)
            self.assertIn("check: fmt-check clippy test hygiene", justfile)
            readme = (dest / "README.md").read_text(encoding="utf-8")
            self.assertNotIn("scripts/test_init_vertical.py", readme)
            self.assertTrue((dest / "crates" / "acme-mcp" / "tests" / "plugin_contract.rs").is_file())
            server_lib = (dest / "crates" / "acme-mcp" / "src" / "lib.rs").read_text(encoding="utf-8")
            self.assertIn("AcmeServer", server_lib)
            self.assertNotIn("VerticalServer", server_lib)

            lock = json.loads((dest / "crates" / "acme-mcp" / "schema-lock.json").read_text(encoding="utf-8"))
            self.assertIn("acme_info", lock["tools"])
            self.assertIn("panel_snapshot", lock["tools"])
            self.assertNotIn("vertical_info", lock["tools"])

            attributes = (dest / ".gitattributes").read_bytes()
            self.assertIn(b"* text=auto eol=lf", attributes)
            self.assertNotIn(b"\r", attributes)
            self.assertEqual(lf_violations(dest), [])

            for path in dest.rglob("*.rs"):
                text = path.read_text(encoding="utf-8")
                self.assertNotIn("vertical_core", text, str(path))
                self.assertNotIn("vertical_mcp", text, str(path))

            metadata = subprocess.run(
                [
                    "cargo",
                    "metadata",
                    "--no-deps",
                    "--format-version",
                    "1",
                    "--manifest-path",
                    str(dest / "Cargo.toml"),
                ],
                capture_output=True,
                text=True,
                check=False,
                cwd=dest,
            )
            self.assertEqual(metadata.returncode, 0, metadata.stderr)
            packages = {
                package["name"]
                for package in json.loads(metadata.stdout)["packages"]
            }
            self.assertEqual(packages, {"acme-core", "acme-mcp"})

            workspace = tomllib.loads((dest / "Cargo.toml").read_text(encoding="utf-8"))
            self.assertEqual(workspace["workspace"]["lints"]["rust"]["unsafe_code"], "forbid")
            for crate in ("acme-core", "acme-mcp"):
                crate_manifest = tomllib.loads(
                    (dest / "crates" / crate / "Cargo.toml").read_text(encoding="utf-8")
                )
                self.assertEqual(crate_manifest["lints"], {"workspace": True})

            if shutil.which("cargo") is not None:
                fmt_probe = subprocess.run(
                    ["cargo", "fmt", "--version"],
                    capture_output=True,
                    text=True,
                    check=False,
                )
                if fmt_probe.returncode == 0:
                    fmt = subprocess.run(
                        ["cargo", "fmt", "--all", "--", "--check"],
                        capture_output=True,
                        text=True,
                        check=False,
                        cwd=dest,
                    )
                    self.assertEqual(fmt.returncode, 0, fmt.stdout + fmt.stderr)

    def test_lf_check_ignores_binary_but_catches_text_cr(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "local.sqlite").write_bytes(b"SQLite format 3\x00\r\n\xff\xfe")
            (root / "LICENSE").write_bytes(b"AGPL\n")
            (root / ".gitattributes").write_bytes(b"* text=auto eol=lf\n")
            self.assertEqual(lf_violations(root), [])

            (root / "LICENSE").write_bytes(b"AGPL\r\n")
            self.assertEqual(lf_violations(root), [str(root / "LICENSE")])

    def test_rejects_invalid_inputs(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            bad = subprocess.run(
                [sys.executable, str(SCRIPT), "--slug", "Acme", "--playful", "f*ckacme", "--accent", "#84CC16", "--dest", str(Path(tmp) / "x")],
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertNotEqual(bad.returncode, 0)
            bad = subprocess.run(
                [sys.executable, str(SCRIPT), "--slug", "acme", "--playful", "f*ckcacme", "--accent", "#84CC16", "--dest", str(Path(tmp) / "y")],
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertNotEqual(bad.returncode, 0)
            bad = subprocess.run(
                [sys.executable, str(SCRIPT), "--slug", "acme", "--playful", "f*ckacme", "--accent", "84CC16", "--dest", str(Path(tmp) / "z")],
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertNotEqual(bad.returncode, 0)
            bad = subprocess.run(
                [sys.executable, str(SCRIPT), "--slug", "acme", "--playful", "f*ckacme", "--accent", "#84CC16", "--display-name", "bad\nname", "--dest", str(Path(tmp) / "w")],
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertNotEqual(bad.returncode, 0)


if __name__ == "__main__":
    unittest.main(verbosity=2)
