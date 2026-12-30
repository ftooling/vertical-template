#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# Copyright (C) 2026 Furkan Köykıran
"""Hydrate the ftooling vertical template into a new vertical pack.

Usage:
    python3 scripts/init-vertical.py --slug acme --playful 'f*ckacme' --accent '#84CC16'
"""

from __future__ import annotations

import argparse
import json
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

TEMPLATE_ROOT = Path(__file__).resolve().parent.parent

EXCLUDE_DIR_NAMES = {".git", "target", "node_modules", "__pycache__", "dist"}
EXCLUDE_RELATIVE = {
    "Cargo.lock",
    "scripts/init-vertical.py",
    "scripts/test_init_vertical.py",
    "crates/vertical-mcp/tests/hydrate_template.rs",
}

TEXT_SUFFIXES = {
    ".rs",
    ".toml",
    ".md",
    ".json",
    ".yml",
    ".yaml",
    ".sh",
    ".txt",
    ".py",
    ".css",
    ".html",
}
TEXT_NAMES = {"justfile", ".gitignore", ".editorconfig", ".gitattributes"}

SLUG_RE = re.compile(r"^[a-z][a-z0-9-]{1,31}$")
PLAYFUL_RE = re.compile(r"^f\*ck(?!c)[a-z0-9-]{1,31}$")
HEX_RE = re.compile(r"^#[0-9a-fA-F]{6}$")

DARK_BG = "#090D12"
LIGHT_BG = "#F4F5F7"


def _rgb(colour: str) -> tuple[int, int, int]:
    value = colour.lstrip("#")
    return int(value[0:2], 16), int(value[2:4], 16), int(value[4:6], 16)


def _hex(rgb: tuple[int, int, int]) -> str:
    return "#{:02X}{:02X}{:02X}".format(*rgb)


def _channel(value: float) -> float:
    value = value / 255.0
    return value / 12.92 if value <= 0.04045 else ((value + 0.055) / 1.055) ** 2.4


def luminance(colour: str) -> float:
    red, green, blue = _rgb(colour)
    return 0.2126 * _channel(red) + 0.7152 * _channel(green) + 0.0722 * _channel(blue)


def contrast(first: str, second: str) -> float:
    high, low = sorted((luminance(first), luminance(second)), reverse=True)
    return (high + 0.05) / (low + 0.05)


def derive_ink(accent: str, background: str, target: float) -> str:
    """Mix accent toward white on dark surfaces or black on light surfaces until contrast >= target."""
    base = _rgb(accent)
    toward = 255 if luminance(background) < 0.5 else 0
    for step in range(0, 101):
        ratio = step / 100.0
        mixed = tuple(round(channel + (toward - channel) * ratio) for channel in base)
        candidate = _hex(mixed)
        if contrast(candidate, background) >= target:
            return candidate
    return "#FFFFFF" if toward == 255 else "#000000"


def _toml_escape(value: str) -> str:
    return (
        value.replace("\\", "\\\\")
        .replace('"', '\\"')
        .replace("\n", "\\n")
        .replace("\r", "\\r")
        .replace("\t", "\\t")
    )


def _has_control_chars(value: str) -> bool:
    return any(ord(ch) <= 0x1F or 0x7F <= ord(ch) <= 0x9F for ch in value)


def _is_text_file(path: Path) -> bool:
    return path.suffix in TEXT_SUFFIXES or path.name in TEXT_NAMES


def _rewrite_relative(rel: str, slug: str) -> str:
    return rel.replace("vertical-core", f"{slug}-core").replace("vertical-mcp", f"{slug}-mcp")


def rewrite_text(text: str, *, slug: str, playful: str, display_name: str, tagline: str,
                 accent: str, ink_dark: str, ink_light: str) -> str:
    ident = slug.replace("-", "_")
    pascal = "".join(part.capitalize() for part in slug.split("-"))
    # Template-only maintenance steps do not exist in hydrated packs.
    text = text.replace(
        "Run the scaffold tests:\n\n```bash\npython3 scripts/test_init_vertical.py\n"
        "cargo test -p vertical-mcp --test hydrate_template\n```\n\n",
        "",
    )
    text = text.replace(
        "      - name: Hydration test\n        run: python3 scripts/test_init_vertical.py\n",
        "",
    )
    text = text.replace(
        "test-scripts:\n    python3 scripts/test_init_vertical.py\n\n",
        "",
    )
    text = text.replace(
        "check: fmt-check clippy test test-scripts hygiene",
        "check: fmt-check clippy test hygiene",
    )
    text = text.replace(
        "scripts/init-vertical.py           hydration script\n"
        "scripts/test_init_vertical.py      hydration unit test\n",
        "",
    )
    text = text.replace(
        "python3 scripts/init-vertical.py",
        f"# scaffolded from ftooling/vertical-template for {slug}",
    )
    text = text.replace("Vertical Status", f"{display_name} Status")
    text = text.replace("Vertical Details", f"{display_name} Details")
    text = text.replace("Vertical Items", f"{display_name} Items")
    text = text.replace("Vertical Activity", f"{display_name} Activity")
    replacements = [
        ("vertical-core", f"{slug}-core"),
        ("vertical-mcp", f"{slug}-mcp"),
        ("vertical_core", f"{ident}_core"),
        ("vertical_mcp", f"{ident}_mcp"),
        ("vertical_info", f"{ident}_info"),
        ("vertical_status", f"{ident}_status"),
        ("vertical-status", f"{slug}-status"),
        ("panel-status", f"{slug}-panel-status"),
        ("panel-details", f"{slug}-panel-details"),
        ("panel-items", f"{slug}-panel-items"),
        ("panel-activity", f"{slug}-panel-activity"),
        ("VerticalIdentity", f"{pascal}Identity"),
        ("VerticalServer", f"{pascal}Server"),
        ("f*ckvertical", playful),
        ("https://github.com/ftooling/vertical-template", f"https://github.com/ftooling/{slug}"),
        ("#64748B", accent),
        ("#94A3B8", ink_dark),
        ("#475569", ink_light),
    ]
    for old, new in replacements:
        text = text.replace(old, new)

    text = re.sub(r'(?m)^name = "vertical"$', f'name = "{slug}"', text)
    text = re.sub(r'(?m)^provide = \["vertical"\]$', f'provide = ["{slug}"]', text)
    text = re.sub(r'(?m)^id = "vertical"$', f'id = "{slug}"', text)
    text = re.sub(
        r'(?m)^description = "Reusable ftooling vertical pack template for fcode"$',
        f'description = "{_toml_escape(display_name)} vertical pack for fcode"',
        text,
    )
    text = re.sub(
        r'(?m)^display_name = "Vertical"$',
        f'display_name = "{_toml_escape(display_name)}"',
        text,
    )
    text = re.sub(
        r'(?m)^tagline = ".*"$',
        f'tagline = "{_toml_escape(tagline)}"',
        text,
    )
    text = re.sub(
        r'(?m)^pub const DISPLAY_NAME: &str = "Vertical";$',
        f'pub const DISPLAY_NAME: &str = "{_toml_escape(display_name)}";',
        text,
    )
    text = re.sub(
        r'(?m)^(\s*)slug: "vertical"\.to_string\(\),$',
        rf'\1slug: "{slug}".to_string(),',
        text,
    )
    if text.startswith("# Vertical\n"):
        text = f"# {display_name}\n" + text[len("# Vertical\n"):]
    return text


def format_hydrated(dest: Path) -> bool:
    """Run `cargo fmt --all` when cargo and rustfmt are available.

    Renaming `vertical-core`/`vertical-mcp` changes the alphabetical order of
    `use` declarations, so a fresh hydration must be formatted before it can
    pass `cargo fmt --all -- --check`. Returns True when formatting ran.
    """
    cargo = shutil.which("cargo")
    if cargo is None:
        return False
    probe = subprocess.run(
        [cargo, "fmt", "--version"],
        capture_output=True,
        text=True,
        check=False,
    )
    if probe.returncode != 0:
        return False
    formatted = subprocess.run(
        [cargo, "fmt", "--all"],
        cwd=dest,
        capture_output=True,
        text=True,
        check=False,
    )
    if formatted.returncode != 0:
        raise SystemExit(
            "error: cargo fmt --all failed after hydration:\n"
            f"{formatted.stdout}{formatted.stderr}"
        )
    return True


def hydrate(args: argparse.Namespace) -> Path:
    slug = args.slug
    playful = args.playful
    accent = args.accent.upper()
    if not SLUG_RE.match(slug):
        raise SystemExit("error: --slug must match [a-z][a-z0-9-]{1,31}")
    if not PLAYFUL_RE.match(playful):
        raise SystemExit("error: --playful must match f*ck<lowercase tail> without a doubled c")
    if not HEX_RE.match(accent):
        raise SystemExit("error: --accent must be #RRGGBB")
    display_name = args.display_name or slug
    tagline = args.tagline or f"{display_name} vertical pack for fcode"
    if not display_name.strip() or len(display_name.encode("utf-8")) > 120 or _has_control_chars(display_name):
        raise SystemExit("error: --display-name must be 1..=120 bytes without control characters")
    if len(tagline.encode("utf-8")) > 240 or _has_control_chars(tagline):
        raise SystemExit("error: --tagline must be at most 240 bytes without control characters")
    ink_dark = (args.accent_ink_dark or derive_ink(accent, DARK_BG, 6.0)).upper()
    ink_light = (args.accent_ink_light or derive_ink(accent, LIGHT_BG, 4.5)).upper()
    for label, colour in (("dark ink", ink_dark), ("light ink", ink_light)):
        if not HEX_RE.match(colour):
            raise SystemExit(f"error: --accent-ink {label} must be #RRGGBB")

    dest = Path(args.dest).expanduser().resolve() if args.dest else (Path.cwd() / slug).resolve()
    if dest.exists() and any(dest.iterdir()):
        raise SystemExit(f"error: destination {dest} exists and is not empty")

    for dirpath, dirnames, filenames in os.walk(TEMPLATE_ROOT):
        dirnames[:] = sorted(name for name in dirnames if name not in EXCLUDE_DIR_NAMES)
        base = Path(dirpath)
        for filename in sorted(filenames):
            source = base / filename
            rel = source.relative_to(TEMPLATE_ROOT).as_posix()
            if rel in EXCLUDE_RELATIVE:
                continue
            target = dest / _rewrite_relative(rel, slug)
            target.parent.mkdir(parents=True, exist_ok=True)
            if _is_text_file(source):
                text = source.read_text(encoding="utf-8")
                rewritten = rewrite_text(
                    text,
                    slug=slug,
                    playful=playful,
                    display_name=display_name,
                    tagline=tagline,
                    accent=accent,
                    ink_dark=ink_dark,
                    ink_light=ink_light,
                )
                if rel == "crates/vertical-mcp/schema-lock.json":
                    lock = json.loads(rewritten)
                    lock["tools"] = {
                        key.replace("vertical_info", f"{slug.replace('-', '_')}_info"): value
                        for key, value in sorted(lock["tools"].items())
                    }
                    rewritten = json.dumps(lock, indent=2) + "\n"
                # Always emit LF: on Windows, Path.write_text() translates
                # "\n" to os.linesep (CRLF), which breaks byte-exact checks
                # such as the embedded schema-lock.json in hydrated packs.
                with target.open("w", encoding="utf-8", newline="\n") as handle:
                    handle.write(rewritten)
                if source.suffix == ".sh":
                    target.chmod(0o755)
            else:
                shutil.copy2(source, target)

    formatted = format_hydrated(dest)
    print(f"hydrated {dest}")
    if formatted:
        print("  formatted:       cargo fmt --all")
    else:
        print("  formatted:       skipped (cargo/rustfmt not available)")
    print(f"  slug:            {slug}")
    print(f"  playful name:    {playful}")
    print(f"  accent:          {accent}")
    print(f"  accent ink dark: {ink_dark} (contrast {contrast(ink_dark, DARK_BG):.2f}:1 on {DARK_BG})")
    print(f"  accent ink light:{ink_light} (contrast {contrast(ink_light, LIGHT_BG):.2f}:1 on {LIGHT_BG})")
    print("next steps:")
    print(f"  cd {dest}")
    print("  cargo test --workspace")
    print(f"  cargo run -p {slug}-mcp -- --print-schema-lock > crates/{slug}-mcp/schema-lock.json")
    return dest


def parse_args(argv: list[str]) -> argparse.Namespace:
    parser = argparse.ArgumentParser(description="Hydrate the ftooling vertical template")
    parser.add_argument("--slug", required=True, help="lowercase vertical slug, for example fsecurity")
    parser.add_argument("--playful", required=True, help="playful wordmark, for example f*cksecurity")
    parser.add_argument("--accent", required=True, help="primary accent as #RRGGBB")
    parser.add_argument("--display-name", default=None, help="formal display name (default: slug)")
    parser.add_argument("--tagline", default=None, help="one-line tagline")
    parser.add_argument("--accent-ink-dark", default=None, help="accent ink on #090D12 (derived if omitted)")
    parser.add_argument("--accent-ink-light", default=None, help="accent ink on #F4F5F7 (derived if omitted)")
    parser.add_argument("--dest", default=None, help="destination directory (default: ./<slug>)")
    return parser.parse_args(argv)


def main(argv: list[str]) -> int:
    hydrate(parse_args(argv))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
