// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Furkan Köykıran

//! `vertical-mcp` stdio entry point.
//!
//! Protocol traffic uses stdout; diagnostics go to stderr so JSON-RPC frames
//! are never corrupted.

use vertical_mcp::{
    SERVER_NAME, SERVER_VERSION, VerticalServer, render_lock, serve_stdio, tool_specs,
};

const HELP: &str = "\
vertical-mcp: template MCP server for an ftooling vertical pack

USAGE:
    vertical-mcp [OPTIONS]

OPTIONS:
    --print-schema-lock    Print the SHA-256 lock for the current registry and exit
    --print-panel <ID>     Print one panel snapshot as JSON and exit
    --version              Print the version and exit
    -h, --help             Print this help and exit
";

#[tokio::main]
async fn main() -> std::process::ExitCode {
    let mut args = std::env::args().skip(1);
    if let Some(arg) = args.next() {
        match arg.as_str() {
            "--print-schema-lock" => {
                print!("{}", render_lock(&tool_specs()));
                return std::process::ExitCode::SUCCESS;
            }
            "--print-panel" => {
                let Some(panel) = args.next() else {
                    eprintln!("vertical-mcp: --print-panel requires an id");
                    return std::process::ExitCode::FAILURE;
                };
                let server = VerticalServer::new();
                if let Err(error) = server.validate() {
                    eprintln!("vertical-mcp: {error}");
                    return std::process::ExitCode::FAILURE;
                }
                let Some(spec) = tool_specs()
                    .into_iter()
                    .find(|spec| spec.name == "panel_snapshot")
                else {
                    eprintln!("vertical-mcp: panel_snapshot tool is missing");
                    return std::process::ExitCode::FAILURE;
                };
                match spec.call(&server, serde_json::json!({ "panel": panel })) {
                    Ok(value) => {
                        println!("{value}");
                        return std::process::ExitCode::SUCCESS;
                    }
                    Err(error) => {
                        eprintln!("vertical-mcp: {error}");
                        return std::process::ExitCode::FAILURE;
                    }
                }
            }
            "--version" => {
                println!("{SERVER_NAME} {SERVER_VERSION}");
                return std::process::ExitCode::SUCCESS;
            }
            "-h" | "--help" => {
                print!("{HELP}");
                return std::process::ExitCode::SUCCESS;
            }
            other => {
                eprintln!("vertical-mcp: unknown argument `{other}`; try --help");
                return std::process::ExitCode::FAILURE;
            }
        }
    }
    match serve_stdio(VerticalServer::new()).await {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("vertical-mcp: {error}");
            std::process::ExitCode::FAILURE
        }
    }
}
