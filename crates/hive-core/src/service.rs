//! One entry point for running and stopping any kind of project.
//!
//! Laravel, PHP and WordPress projects delegate to their own server modules. The
//! Node-based types (Node.js, Next.js, React, Vite, Vue) run their package script, and
//! static sites are served by the built-in file server.

use std::path::Path;
use std::process::{Command, Stdio};

use serde::{Deserialize, Serialize};

use crate::core::database::models::{self, ServerRecord};
use crate::core::storage::projects::ProjectInfo;
use crate::core::system::process::PROCESS_REGISTRY;
use crate::modules::common::path::expand_home;
use crate::modules::common::server::{
    append_log, ensure_log_dir, free_port, kill_pid_tree, pipe_to_log, port_is_open,
    project_name_from_path, server_alive,
};
use crate::modules::common::static_server;
use crate::modules::common::utils::setup_path;

/// A running (or recently running) dev server.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ServerInfo {
    pub project_path: String,
    pub project_name: String,
    pub project_type: String,
    pub port: u16,
    pub pid: u32,
    pub url: String,
    pub started_at: String,
    pub is_running: bool,
}

impl From<ServerRecord> for ServerInfo {
    fn from(r: ServerRecord) -> Self {
        Self {
            project_path: r.project_path,
            project_name: r.project_name,
            project_type: r.project_type,
            port: r.port,
            pid: r.pid,
            url: r.url,
            started_at: r.started_at,
            is_running: r.is_running,
        }
    }
}

/// Project types Hive can run.
pub const RUNNABLE_TYPES: [&str; 9] =
    ["laravel", "php", "wordpress", "nodejs", "nextjs", "react", "vite", "vue", "static"];

pub fn is_runnable(project_type: &str) -> bool {
    RUNNABLE_TYPES.contains(&project_type)
}

fn alive(rec: &ServerRecord) -> bool {
    if rec.project_type == "static" {
        static_server::is_serving(&rec.project_path)
    } else {
        server_alive(rec.pid, rec.port)
    }
}

/// Start the project's dev server and return its status.
pub async fn start_project(project: &ProjectInfo) -> Result<ServerInfo, String> {
    let path = expand_home(&project.path).to_string_lossy().to_string();
    if !Path::new(&path).is_dir() {
        return Err(format!("Project folder not found: {path}"));
    }
    match project.project_type.as_str() {
        "laravel" => crate::modules::laravel::start_laravel_project(path)
            .await
            .map(|s| ServerInfo {
                project_path: s.project_path,
                project_name: s.project_name,
                project_type: s.project_type,
                port: s.port,
                pid: s.pid,
                url: s.url,
                started_at: s.started_at,
                is_running: s.is_running,
            }),
        "php" => crate::modules::php::start_php_project(path).await.map(|s| ServerInfo {
            project_path: s.project_path,
            project_name: s.project_name,
            project_type: s.project_type,
            port: s.port,
            pid: s.pid,
            url: s.url,
            started_at: s.started_at,
            is_running: s.is_running,
        }),
        "wordpress" => crate::modules::wordpress::start_wordpress_project(path)
            .await
            .map(|s| ServerInfo {
                project_path: s.project_path,
                project_name: s.project_name,
                project_type: s.project_type,
                port: s.port,
                pid: s.pid,
                url: s.url,
                started_at: s.started_at,
                is_running: s.is_running,
            }),
        "static" => tokio::task::spawn_blocking({
            let project = project.clone();
            move || start_static(&project, &path)
        })
        .await
        .map_err(|e| e.to_string())?,
        "nodejs" | "nextjs" | "react" | "vite" | "vue" => tokio::task::spawn_blocking({
            let project = project.clone();
            move || start_node(&project, &path)
        })
        .await
        .map_err(|e| e.to_string())?,
        other => Err(format!("Hive cannot run '{other}' projects yet.")),
    }
}

/// Stop the project's dev server. Stopping a server that is not running succeeds.
pub async fn stop_project(project_path: &str, project_type: &str) -> Result<(), String> {
    let path = expand_home(project_path).to_string_lossy().to_string();
    match project_type {
        "laravel" => crate::modules::laravel::stop_laravel_project(path).await.map(|_| ()),
        "php" => crate::modules::php::stop_php_project(path).await.map(|_| ()),
        "wordpress" => crate::modules::wordpress::stop_wordpress_project(path).await.map(|_| ()),
        "static" => {
            let port = models::get_server(&path).ok().flatten().map(|r| r.port).unwrap_or(0);
            static_server::stop_and_wake(&path, port);
            models::mark_stopped(&path).map_err(|e| e.to_string())
        }
        _ => {
            PROCESS_REGISTRY.kill_tree(&path);
            if let Ok(Some(rec)) = models::get_server(&path) {
                if rec.is_running {
                    kill_pid_tree(rec.pid);
                }
            }
            models::mark_stopped(&path).map_err(|e| e.to_string())
        }
    }
}

/// Every server that is genuinely alive. Records whose process has gone are marked stopped.
pub fn running_servers() -> Vec<ServerInfo> {
    let records = models::get_all_running_servers().unwrap_or_default();
    let mut live = Vec::with_capacity(records.len());
    for rec in records {
        if alive(&rec) {
            live.push(rec.into());
        } else {
            let _ = models::mark_stopped(&rec.project_path);
        }
    }
    live
}

pub fn server_info(project_path: &str) -> Option<ServerInfo> {
    let path = expand_home(project_path).to_string_lossy().to_string();
    let rec = models::get_server(&path).ok().flatten()?;
    if rec.is_running && !alive(&rec) {
        let _ = models::mark_stopped(&path);
        let mut info: ServerInfo = rec.into();
        info.is_running = false;
        return Some(info);
    }
    Some(rec.into())
}

/// The last `lines` lines of the project's server log.
pub async fn server_log(project_name: &str, lines: usize) -> Vec<String> {
    crate::modules::laravel::get_server_logs(project_name.to_string(), Some(lines))
        .await
        .unwrap_or_default()
}

pub async fn clear_server_log(project_name: &str) {
    let _ = crate::modules::laravel::clear_server_logs(project_name.to_string()).await;
}

// ── static sites ────────────────────────────────────────────────────────────────────────────

fn start_static(project: &ProjectInfo, path: &str) -> Result<ServerInfo, String> {
    let name = project_name_from_path(path);
    ensure_log_dir(&name)?;
    if let Some(rec) = models::get_server(path).map_err(|e| e.to_string())? {
        if rec.is_running && alive(&rec) {
            return Ok(rec.into());
        }
    }
    let port = free_port(project.port.unwrap_or(8080));
    static_server::start(path, std::path::PathBuf::from(path), port)?;
    let url = format!("http://localhost:{port}");
    let started_at = chrono::Utc::now().to_rfc3339();
    append_log(&name, &format!("=== Static server started on port {port} ==="), false);
    models::upsert_server(path, &name, "static", port, std::process::id(), &url, &started_at, None)
        .map_err(|e| e.to_string())?;
    Ok(ServerInfo {
        project_path: path.to_string(),
        project_name: name,
        project_type: "static".into(),
        port,
        pid: std::process::id(),
        url,
        started_at,
        is_running: true,
    })
}

// ── node-based projects ─────────────────────────────────────────────────────────────────────

/// The package script a Node project should run, preferring `dev`, then `start`, then `serve`.
pub(crate) fn pick_script(package_json: &str) -> Option<String> {
    let json: serde_json::Value = serde_json::from_str(package_json).ok()?;
    let scripts = json.get("scripts")?.as_object()?;
    ["dev", "start", "serve"].iter().find(|s| scripts.contains_key(**s)).map(|s| s.to_string())
}

/// The extra arguments that make a framework listen on `port`.
pub(crate) fn port_args(project_type: &str, port: u16) -> Vec<String> {
    match project_type {
        "nextjs" => vec!["--".into(), "-p".into(), port.to_string()],
        "vite" | "react" | "vue" => {
            vec!["--".into(), "--port".into(), port.to_string(), "--host".into()]
        }
        _ => Vec::new(),
    }
}

fn start_node(project: &ProjectInfo, path: &str) -> Result<ServerInfo, String> {
    let name = project_name_from_path(path);
    ensure_log_dir(&name)?;
    if let Some(rec) = models::get_server(path).map_err(|e| e.to_string())? {
        if rec.is_running && alive(&rec) {
            return Ok(rec.into());
        }
    }
    let _ = PROCESS_REGISTRY.kill_tree(path);

    let manager = project.package_manager.clone().unwrap_or_else(|| "npm".to_string());
    let default_port = match project.project_type.as_str() {
        "nextjs" => 3000,
        "vite" | "react" | "vue" => 5173,
        _ => 3000,
    };
    let preferred = project.port.unwrap_or(default_port);
    let port = if port_is_open(preferred) { free_port(preferred + 1) } else { preferred };

    let package_json = std::fs::read_to_string(Path::new(path).join("package.json")).unwrap_or_default();
    let script = pick_script(&package_json);

    let mut cmd;
    let described;
    match script {
        Some(script) => {
            let mut args = vec!["run".to_string(), script.clone()];
            args.extend(port_args(&project.project_type, port));
            described = format!("{manager} {}", args.join(" "));
            cmd = launcher(&manager, &args);
        }
        None => {
            let entry = project.entry_point.clone().unwrap_or_else(|| "index.js".to_string());
            described = format!("node {entry}");
            cmd = launcher("node", &[entry]);
        }
    }
    setup_path(&mut cmd);
    cmd.current_dir(path)
        .env("PORT", port.to_string())
        .env("HOST", project.host.clone().unwrap_or_else(|| "0.0.0.0".into()))
        .env("BROWSER", "none")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }

    append_log(&name, &format!("=== Starting: {described} (port {port}) ==="), false);
    let mut child = cmd.spawn().map_err(|e| format!("Failed to start '{described}': {e}"))?;
    let pid = child.id();
    let stdout = child.stdout.take().ok_or("Failed to capture stdout")?;
    let stderr = child.stderr.take().ok_or("Failed to capture stderr")?;
    pipe_to_log(stdout, stderr, name.clone());

    let url = format!("http://localhost:{port}");
    let started_at = chrono::Utc::now().to_rfc3339();
    models::upsert_server(path, &name, &project.project_type, port, pid, &url, &started_at, None)
        .map_err(|e| e.to_string())?;
    PROCESS_REGISTRY.insert(path.to_string(), child);

    Ok(ServerInfo {
        project_path: path.to_string(),
        project_name: name,
        project_type: project.project_type.clone(),
        port,
        pid,
        url,
        started_at,
        is_running: true,
    })
}

/// Build a command for `program`, going through `cmd /C` on Windows where package managers
/// are batch files.
fn launcher(program: &str, args: &[String]) -> Command {
    if cfg!(windows) {
        let mut c = Command::new("cmd");
        c.arg("/C").arg(program).args(args);
        c
    } else {
        let mut c = Command::new(program);
        c.args(args);
        c
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_dev_before_start() {
        let json = r#"{"scripts":{"start":"node a","dev":"vite"}}"#;
        assert_eq!(pick_script(json).as_deref(), Some("dev"));
        assert_eq!(pick_script(r#"{"scripts":{"serve":"x"}}"#).as_deref(), Some("serve"));
        assert_eq!(pick_script(r#"{"scripts":{}}"#), None);
        assert_eq!(pick_script("not json"), None);
    }

    #[test]
    fn framework_port_arguments() {
        assert_eq!(port_args("nextjs", 3001), ["--", "-p", "3001"]);
        assert_eq!(port_args("vite", 5200), ["--", "--port", "5200", "--host"]);
        assert!(port_args("nodejs", 3000).is_empty());
    }

    #[test]
    fn runnable_types() {
        assert!(is_runnable("static"));
        assert!(!is_runnable("django"));
    }
}
