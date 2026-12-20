//! Built-in Model Context Protocol (MCP) server over stdio (`neo-local-server.exe --mcp`).
//! Speaks JSON-RPC 2.0 (line-delimited, MCP 2024-11-05) with zero extra dependencies so
//! AI agents (Antigravity, Claude Desktop, Cursor, Windsurf, VS Code) can manage local stacks directly.

use crate::core::bugs::{self, CreateBugInput};
use crate::core::{database, debug, discovery, services, sites, ssl, util, CoreState};
use serde_json::{json, Value};
use std::io::{self, BufRead, Write};
use std::path::Path;
use std::process::Stdio;
use std::time::Instant;

pub const MCP_PROTOCOL_VERSION: &str = "2024-11-05";

/// Runs the blocking MCP JSON-RPC 2.0 stdio server loop until stdin closes.
pub fn run_mcp_stdio_server() {
    let core = CoreState::init();
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());

    for line in stdin.lock().lines() {
        let Ok(raw) = line else {
            break;
        };
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some(resp) = handle_jsonrpc_line(&core, trimmed) {
            if let Ok(serialized) = serde_json::to_string(&resp) {
                let _ = writeln!(out, "{serialized}");
                let _ = out.flush();
            }
        }
    }
}

/// Processes a single JSON-RPC 2.0 line. Returns `None` for notifications (no `id`).
pub fn handle_jsonrpc_line(core: &CoreState, line: &str) -> Option<Value> {
    let req: Value = match serde_json::from_str(line) {
        Ok(v) => v,
        Err(e) => {
            return Some(json!({
                "jsonrpc": "2.0",
                "id": Value::Null,
                "error": { "code": -32700, "message": format!("Parse error: {e}") }
            }));
        }
    };

    let id = req.get("id").cloned();
    let method = req
        .get("method")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let params = req.get("params").cloned().unwrap_or_else(|| json!({}));

    // JSON-RPC 2.0 notifications omit `id` and must not receive a response.
    if id.is_none() || method.starts_with("notifications/") {
        return None;
    }
    let id = id.unwrap();

    let result = match method {
        "initialize" => Ok(json!({
            "protocolVersion": MCP_PROTOCOL_VERSION,
            "capabilities": {
                "tools": { "listChanged": false }
            },
            "serverInfo": {
                "name": "neolocalserver",
                "version": env!("CARGO_PKG_VERSION")
            },
            "instructions": "Manage the local web development stack in NeoLocalServer: inspect status, start/stop/reload Apache/Nginx/MariaDB/Redis/Mailpit, create or list local .test sites, query or create databases, read error logs, switch PHP/runtime versions, and track bugs."
        })),
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({ "tools": tool_definitions() })),
        "tools/call" => {
            let name = params
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let args = params
                .get("arguments")
                .cloned()
                .unwrap_or_else(|| json!({}));
            match call_tool(core, name, &args) {
                Ok(payload) => Ok(json!({
                    "content": [{ "type": "text", "text": payload }],
                    "isError": false
                })),
                Err(err_msg) => Ok(json!({
                    "content": [{ "type": "text", "text": err_msg }],
                    "isError": true
                })),
            }
        }
        other => Err((-32601, format!("Method not found: {other}"))),
    };

    match result {
        Ok(res) => Some(json!({ "jsonrpc": "2.0", "id": id, "result": res })),
        Err((code, message)) => Some(json!({
            "jsonrpc": "2.0",
            "id": id,
            "error": { "code": code, "message": message }
        })),
    }
}

/// Lists all MCP tools advertised by NeoLocalServer (also rendered in Settings → AI & MCP).
pub fn tool_catalog_summary() -> &'static [(&'static str, &'static str)] {
    &[
        ("nls_get_status", "Workspace info, running services, ports, URLs & SSL trust"),
        ("nls_list_sites", "List all local .test sites, stacks & PHP overrides"),
        ("nls_create_site", "Scaffold a new local site and sync vhosts/SSL/hosts"),
        ("nls_start_service", "Start Apache, Nginx, MySQL/MariaDB, Redis, Mailpit, etc."),
        ("nls_stop_service", "Stop a running local service cleanly"),
        ("nls_reload_service", "Reload a service configuration"),
        ("nls_start_all", "Start all enabled services in the active workspace"),
        ("nls_stop_all", "Stop all running services"),
        ("nls_list_runtimes", "Inspect installed PHP, Apache, MariaDB, phpMyAdmin & tools"),
        ("nls_switch_version", "Switch active PHP, Apache, MariaDB, or phpMyAdmin build"),
        ("nls_list_databases", "List MariaDB/MySQL databases with direct phpMyAdmin URLs"),
        ("nls_create_database", "Create a new UTF8MB4 database"),
        ("nls_run_sql_query", "Run an SQL query against MariaDB/MySQL"),
        ("nls_read_logs", "Tail parsed Apache, Nginx, PHP, or MySQL error logs"),
        ("nls_list_bugs", "List open/closed issues in the built-in bug tracker"),
        ("nls_create_bug", "Log a new bug ticket into the built-in bug tracker"),
        ("nls_sync_sites_ssl", "Regenerate all vhosts, SAN SSL certs & Windows hosts"),
    ]
}

fn tool_definitions() -> Value {
    json!([
        {
            "name": "nls_get_status",
            "description": "Get active workspace profile, running services (PID, ports, RAM/CPU), localhost URL, phpMyAdmin URL, SSL CA trust status, and site count.",
            "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
        },
        {
            "name": "nls_list_sites",
            "description": "List all discovered local sites in the active workspace with their domains, URLs, framework stack, and per-site PHP version.",
            "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
        },
        {
            "name": "nls_create_site",
            "description": "Create a new local site inside www/, generate virtual hosts and SAN SSL certificate, and sync hosts.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "name": { "type": "string", "description": "Folder and subdomain name (e.g. 'myapp' creates myapp.test)" },
                    "template": {
                        "type": "string",
                        "enum": ["blank_php", "static", "laravel_ready", "wordpress_ready"],
                        "description": "Starter template (defaults to 'blank_php')"
                    }
                },
                "required": ["name"]
            }
        },
        {
            "name": "nls_start_service",
            "description": "Start a specific local service.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "service": {
                        "type": "string",
                        "enum": ["apache", "nginx", "mysql", "redis", "memcached", "mailpit", "postgresql", "mongodb"]
                    }
                },
                "required": ["service"]
            }
        },
        {
            "name": "nls_stop_service",
            "description": "Stop a specific running local service.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "service": {
                        "type": "string",
                        "enum": ["apache", "nginx", "mysql", "redis", "memcached", "mailpit", "postgresql", "mongodb"]
                    }
                },
                "required": ["service"]
            }
        },
        {
            "name": "nls_reload_service",
            "description": "Reload a service configuration (restarts gracefully).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "service": {
                        "type": "string",
                        "enum": ["apache", "nginx", "mysql", "redis", "memcached", "mailpit", "postgresql", "mongodb"]
                    }
                },
                "required": ["service"]
            }
        },
        {
            "name": "nls_start_all",
            "description": "Start all enabled services in the active workspace.",
            "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
        },
        {
            "name": "nls_stop_all",
            "description": "Stop all running services in the active workspace.",
            "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
        },
        {
            "name": "nls_list_runtimes",
            "description": "List all discovered runtime versions (PHP, Apache, Nginx, MariaDB/MySQL, phpMyAdmin, Redis, Mailpit, Node.js, Python, PostgreSQL, MongoDB).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "category": {
                        "type": "string",
                        "description": "Optional filter: apache, nginx, php, mysql, phpmyadmin, redis, memcached, mailpit, postgresql, mongodb, nodejs, python"
                    }
                }
            }
        },
        {
            "name": "nls_switch_version",
            "description": "Switch the active version of a runtime (e.g. PHP, Apache, MariaDB/MySQL, or phpMyAdmin) and regenerate configs.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "category": {
                        "type": "string",
                        "enum": ["apache", "nginx", "php", "mysql", "phpmyadmin", "redis", "memcached", "mailpit", "postgresql", "mongodb", "nodejs", "python"]
                    },
                    "version": {
                        "type": "string",
                        "description": "Folder name (or full path for phpMyAdmin) from nls_list_runtimes"
                    }
                },
                "required": ["category", "version"]
            }
        },
        {
            "name": "nls_list_databases",
            "description": "List all databases in the active MariaDB/MySQL server along with direct phpMyAdmin URLs.",
            "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
        },
        {
            "name": "nls_create_database",
            "description": "Create a new UTF8MB4 database in the active MariaDB/MySQL server.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "name": { "type": "string", "description": "Database name (alphanumeric, hyphens, underscores)" }
                },
                "required": ["name"]
            }
        },
        {
            "name": "nls_run_sql_query",
            "description": "Run an SQL statement against the active MariaDB/MySQL server and return tabular results (capped at 64 KB).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "sql": { "type": "string", "description": "SQL query to execute" },
                    "database": { "type": "string", "description": "Optional target database name" }
                },
                "required": ["sql"]
            }
        },
        {
            "name": "nls_read_logs",
            "description": "List log sources or read parsed tail lines from Apache, Nginx, PHP, or MySQL error logs.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "source": { "type": "string", "description": "Log source ID: apache_error (alias: apache), nginx_error (alias: nginx), php_error (alias: php), mysql_error (alias: mysql). Omit to list available sources." },
                    "tail_lines": { "type": "integer", "description": "Number of tail lines to read (default 60, max 300)" }
                }
            }
        },
        {
            "name": "nls_list_bugs",
            "description": "List issues tracked in NeoLocalServer's built-in Debug & Bugs tracker.",
            "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
        },
        {
            "name": "nls_create_bug",
            "description": "Create a new bug ticket in NeoLocalServer's built-in bug tracker.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "title": { "type": "string" },
                    "description": { "type": "string" },
                    "severity": { "type": "string", "enum": ["critical", "high", "medium", "low"] },
                    "site": { "type": "string" },
                    "service": { "type": "string" }
                },
                "required": ["title"]
            }
        },
        {
            "name": "nls_sync_sites_ssl",
            "description": "Regenerate Apache/Nginx virtual hosts, SAN SSL certificate, and Windows hosts entries for all local sites.",
            "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
        }
    ])
}

fn call_tool(core: &CoreState, name: &str, args: &Value) -> Result<String, String> {
    let profile = core.active_profile();
    match name {
        "nls_get_status" => {
            let mut running = core.services.lock().unwrap();
            let statuses = services::collect_statuses(&profile, &mut running);
            drop(running);
            let site_list = sites::scan_sites(&profile);
            let ssl_status = ssl::get_ssl_status(&profile.resolved_ssl_dir());
            let out = json!({
                "app_version": env!("CARGO_PKG_VERSION"),
                "profile": {
                    "id": profile.id,
                    "name": profile.name,
                    "root_dir": profile.root_dir,
                    "document_root": profile.document_root,
                    "hostname_template": profile.hostname_template,
                    "linked_from": profile.linked_from,
                    "active_versions": profile.active_versions,
                    "active_phpmyadmin": profile.active_phpmyadmin,
                    "phpmyadmin_enabled": profile.phpmyadmin_enabled
                },
                "urls": {
                    "localhost": core.localhost_url(),
                    "phpmyadmin": core.phpmyadmin_url(None)
                },
                "ssl": ssl_status,
                "site_count": site_list.len(),
                "services": statuses
            });
            serde_json::to_string_pretty(&out).map_err(|e| e.to_string())
        }
        "nls_list_sites" => {
            let list = sites::scan_sites(&profile);
            serde_json::to_string_pretty(&list).map_err(|e| e.to_string())
        }
        "nls_create_site" => {
            let site_name = args
                .get("name")
                .and_then(Value::as_str)
                .ok_or("Missing required argument 'name'")?;
            let template = args
                .get("template")
                .and_then(Value::as_str)
                .unwrap_or("blank_php");
            let created = sites::create_quick_app(&profile, site_name, template)?;
            let sync_msg = core.sync_sites_hosts_and_ssl().unwrap_or_else(|e| e);
            serde_json::to_string_pretty(&json!({
                "site": created,
                "sync": sync_msg
            }))
            .map_err(|e| e.to_string())
        }
        "nls_start_service" => {
            let svc = args
                .get("service")
                .and_then(Value::as_str)
                .ok_or("Missing required argument 'service'")?;
            let mut running = core.services.lock().unwrap();
            services::start_service(svc, &profile, &mut running)
        }
        "nls_stop_service" => {
            let svc = args
                .get("service")
                .and_then(Value::as_str)
                .ok_or("Missing required argument 'service'")?;
            let mut running = core.services.lock().unwrap();
            services::stop_service(svc, &profile, &mut running)
        }
        "nls_reload_service" => {
            let svc = args
                .get("service")
                .and_then(Value::as_str)
                .ok_or("Missing required argument 'service'")?;
            let mut running = core.services.lock().unwrap();
            services::reload_service(svc, &profile, &mut running)
        }
        "nls_start_all" => {
            let res = core.start_all_services();
            serde_json::to_string_pretty(&res).map_err(|e| e.to_string())
        }
        "nls_stop_all" => {
            let msgs = core.stop_all_services();
            serde_json::to_string_pretty(&json!({ "stopped": msgs })).map_err(|e| e.to_string())
        }
        "nls_list_runtimes" => {
            let disc = discovery::discover_all_with_pma(
                Path::new(&profile.root_dir),
                &profile.active_versions,
                &profile.active_phpmyadmin,
            );
            let filter = args.get("category").and_then(Value::as_str);
            let value = match filter {
                Some("apache") => json!({ "apache": disc.apache }),
                Some("nginx") => json!({ "nginx": disc.nginx }),
                Some("php") => json!({ "php": disc.php }),
                Some("mysql") => json!({ "mysql": disc.mysql }),
                Some("phpmyadmin") => json!({ "phpmyadmin": disc.phpmyadmin }),
                Some("redis") => json!({ "redis": disc.redis }),
                Some("memcached") => json!({ "memcached": disc.memcached }),
                Some("mailpit") => json!({ "mailpit": disc.mailpit }),
                Some("postgresql") => json!({ "postgresql": disc.postgresql }),
                Some("mongodb") => json!({ "mongodb": disc.mongodb }),
                Some("nodejs") => json!({ "nodejs": disc.nodejs }),
                Some("python") => json!({ "python": disc.python }),
                Some(other) => return Err(format!("Unknown runtime category '{other}'")),
                None => serde_json::to_value(&disc).map_err(|e| e.to_string())?,
            };
            serde_json::to_string_pretty(&value).map_err(|e| e.to_string())
        }
        "nls_switch_version" => {
            let cat = args
                .get("category")
                .and_then(Value::as_str)
                .ok_or("Missing required argument 'category'")?;
            let ver = args
                .get("version")
                .and_then(Value::as_str)
                .ok_or("Missing required argument 'version'")?;
            if cat == "phpmyadmin" {
                core.set_active_phpmyadmin(ver)?;
            } else {
                core.set_active_version(cat, ver)?;
            }
            Ok(format!("Switched {cat} to '{ver}' and regenerated configs."))
        }
        "nls_list_databases" => {
            let ov = database::list_databases_full(&profile);
            let active_list = if ov.running {
                &ov.live_databases
            } else {
                &ov.offline_databases
            };
            let links: Vec<Value> = active_list
                .iter()
                .map(|db| {
                    json!({
                        "name": db,
                        "phpmyadmin_url": core.phpmyadmin_url(Some(db))
                    })
                })
                .collect();
            let db_port = profile.services.get("mysql").map(|c| c.port).unwrap_or(3306);
            serde_json::to_string_pretty(&json!({
                "engine": ov.engine,
                "version": ov.version,
                "port": db_port,
                "running": ov.running,
                "error": ov.error,
                "databases": links
            }))
            .map_err(|e| e.to_string())
        }
        "nls_create_database" => {
            let db = args
                .get("name")
                .and_then(Value::as_str)
                .ok_or("Missing required argument 'name'")?;
            database::create_database(&profile, db)
        }
        "nls_run_sql_query" => {
            let sql = args
                .get("sql")
                .and_then(Value::as_str)
                .ok_or("Missing required argument 'sql'")?;
            let db = args.get("database").and_then(Value::as_str);
            database::run_sql_query(&profile, db, sql)
        }
        "nls_read_logs" => {
            let sources = debug::list_log_sources(&profile);
            let Some(src_id) = args.get("source").and_then(Value::as_str) else {
                return serde_json::to_string_pretty(&json!({ "sources": sources }))
                    .map_err(|e| e.to_string());
            };
            let tail = args
                .get("tail_lines")
                .and_then(Value::as_u64)
                .unwrap_or(60)
                .clamp(1, 300) as usize;
            let entries = debug::read_parsed_logs(&profile, src_id, tail)?;
            serde_json::to_string_pretty(&entries).map_err(|e| e.to_string())
        }
        "nls_list_bugs" => {
            let list = bugs::load_bugs_from(&bugs::bugs_file_path());
            serde_json::to_string_pretty(&list).map_err(|e| e.to_string())
        }
        "nls_create_bug" => {
            let title = args
                .get("title")
                .and_then(Value::as_str)
                .ok_or("Missing required argument 'title'")?
                .to_string();
            let input = CreateBugInput {
                site_name: args
                    .get("site")
                    .and_then(Value::as_str)
                    .unwrap_or("general")
                    .to_string(),
                title,
                description: args
                    .get("description")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string(),
                severity: args
                    .get("severity")
                    .and_then(Value::as_str)
                    .unwrap_or("medium")
                    .to_string(),
                tags: {
                    let mut t = vec!["mcp".into()];
                    if let Some(svc) = args.get("service").and_then(Value::as_str) {
                        if !svc.trim().is_empty() {
                            t.push(svc.trim().to_string());
                        }
                    }
                    t
                },
                file_path: None,
                line_number: None,
                log_excerpt: None,
                php_version: profile.active_versions.php.clone(),
            };
            let created = bugs::create_bug_in(&bugs::bugs_file_path(), input)?;
            serde_json::to_string_pretty(&created).map_err(|e| e.to_string())
        }
        "nls_sync_sites_ssl" => core.sync_sites_hosts_and_ssl(),
        other => Err(format!("Unknown tool: {other}")),
    }
}

/// Returns the resolved path of the current `neo-local-server.exe` binary.
pub fn current_binary_path() -> String {
    std::env::current_exe()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|_| r"C:\NeoLocalServer\neo-local-server.exe".into())
}

/// Generates a ready-to-paste MCP client configuration snippet for Antigravity,
/// Claude Desktop, Claude Code, Cursor, Windsurf, and VS Code.
pub fn mcp_client_config_json() -> String {
    let exe = current_binary_path();
    let cfg = json!({
        "mcpServers": {
            "neolocalserver": {
                "command": exe,
                "args": ["--mcp"]
            }
        }
    });
    serde_json::to_string_pretty(&cfg).unwrap_or_default()
}

/// Spawns `current_exe() --mcp` over real stdio pipes, runs `initialize` + `tools/list`,
/// and verifies JSON-RPC responses end-to-end.
pub fn run_mcp_self_test() -> Result<String, String> {
    let exe = std::env::current_exe().map_err(|e| format!("Cannot resolve exe path: {e}"))?;
    let started = Instant::now();
    let mut child = util::silent_cmd(&exe)
        .arg("--mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("Failed to spawn MCP server: {e}"))?;

    if let Some(mut stdin) = child.stdin.take() {
        let _ = writeln!(
            stdin,
            r#"{{"jsonrpc":"2.0","id":1,"method":"initialize","params":{{"protocolVersion":"2024-11-05","capabilities":{{}},"clientInfo":{{"name":"self-test","version":"1.0"}}}}}}"#
        );
        let _ = writeln!(
            stdin,
            r#"{{"jsonrpc":"2.0","method":"notifications/initialized"}}"#
        );
        let _ = writeln!(
            stdin,
            r#"{{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{{}}}}"#
        );
        let _ = stdin.flush();
    }

    let output = child
        .wait_with_output()
        .map_err(|e| format!("MCP server did not finish cleanly: {e}"))?;
    let ms = started.elapsed().as_millis();
    let stdout_str = String::from_utf8_lossy(&output.stdout);
    let lines: Vec<&str> = stdout_str
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    if lines.len() < 2 {
        return Err(format!(
            "Expected 2 JSON-RPC responses, got {} (exit={:?}).",
            lines.len(),
            output.status.code()
        ));
    }
    let init_resp: Value =
        serde_json::from_str(lines[0]).map_err(|e| format!("Invalid initialize JSON: {e}"))?;
    let tools_resp: Value =
        serde_json::from_str(lines[1]).map_err(|e| format!("Invalid tools/list JSON: {e}"))?;
    let proto = init_resp
        .pointer("/result/protocolVersion")
        .and_then(Value::as_str)
        .unwrap_or("unknown");
    let count = tools_resp
        .pointer("/result/tools")
        .and_then(Value::as_array)
        .map(Vec::len)
        .unwrap_or(0);
    if count == 0 {
        return Err("MCP server returned 0 tools.".into());
    }
    Ok(format!(
        "MCP Live OK — {count} tools ready in {ms} ms (protocol {proto})"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::config::AppConfig;
    use std::collections::HashMap;
    use std::sync::atomic::AtomicBool;
    use std::sync::{Arc, Mutex};
    use sysinfo::System;

    fn mock_core() -> CoreState {
        CoreState {
            config: Mutex::new(AppConfig::default()),
            services: Mutex::new(HashMap::new()),
            tunnels: Mutex::new(HashMap::new()),
            cancel_install: Arc::new(AtomicBool::new(false)),
            sys: Mutex::new(System::new()),
            auto_sync_notice: Mutex::new(None),
        }
    }

    #[test]
    fn handles_mcp_initialize_tools_list_and_notifications() {
        let core = mock_core();

        let init = handle_jsonrpc_line(
            &core,
            r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#,
        )
        .expect("initialize returns response");
        assert_eq!(init["result"]["protocolVersion"], MCP_PROTOCOL_VERSION);
        assert_eq!(init["result"]["serverInfo"]["name"], "neolocalserver");

        // Notifications must not emit any stdout message
        assert!(handle_jsonrpc_line(
            &core,
            r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
        )
        .is_none());

        let tools = handle_jsonrpc_line(
            &core,
            r#"{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}"#,
        )
        .expect("tools/list returns response");
        let arr = tools["result"]["tools"].as_array().unwrap();
        assert_eq!(arr.len(), tool_catalog_summary().len());
        assert!(arr.iter().any(|t| t["name"] == "nls_get_status"));
        assert!(arr.iter().any(|t| t["name"] == "nls_run_sql_query"));

        // Unknown tool returns MCP tool error without crashing JSON-RPC
        let err_call = handle_jsonrpc_line(
            &core,
            r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"does_not_exist","arguments":{}}}"#,
        )
        .unwrap();
        assert_eq!(err_call["result"]["isError"], true);
    }
}
