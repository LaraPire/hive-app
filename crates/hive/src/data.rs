//! Loading and mutating data through `hive-core`, always off the UI thread.

use std::sync::Mutex;
use std::time::Duration;

use hive_core::core;
use hive_core::types::UserConfig;
use hive_core::modules;
use hive_core::service;

use crate::app::{Page, State, go};
use crate::bridge;
use crate::i18n::tr;
use crate::ui::Tone;

/// The project whose log the detail page is showing: (folder path, project name).
static WATCHED: Mutex<Option<(String, String)>> = Mutex::new(None);

pub fn watch_project(path: Option<String>) {
    let entry = path.map(|p| {
        let name = std::path::Path::new(&p)
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        (p, name)
    });
    if let Ok(mut slot) = WATCHED.lock() {
        *slot = entry;
    }
}

/// Everything the app needs at launch.
pub fn load_all() {
    bridge::blocking(
        || {
            let _ = core::initialize_hive();
            core::get_user_config().unwrap_or_default()
        },
        |s: &mut State, cfg: UserConfig| {
            s.settings.sync_from(&cfg);
            s.apply_config(cfg);
        },
    );
    refresh_projects();
    refresh_environment();
    start_poller();
}

pub fn refresh_projects() {
    bridge::blocking(
        || (core::list_all_projects().unwrap_or_default(), service::running_servers()),
        |s: &mut State, (projects, servers)| {
            s.projects = projects;
            s.projects_loaded = true;
            s.servers = servers;
        },
    );
}

pub fn refresh_environment() {
    bridge::blocking(
        || {
            (
                core::detect_php().ok(),
                core::detect_node().ok(),
                Some(modules::detect_docker()),
                Some(modules::detect_cloudflared()),
            )
        },
        |s: &mut State, (php, node, docker, cloudflared)| {
            s.env.php = php;
            s.env.node = node;
            s.env.docker = docker;
            s.env.cloudflared = cloudflared;
            s.env.loaded = true;
        },
    );
}

pub fn refresh_docker(s: &mut State) {
    s.docker.loading = true;
    let all = s.docker.show_all;
    bridge::run(
        async move {
            let info = modules::detect_docker();
            if !(info.installed && info.daemon_running) {
                return (Vec::new(), None);
            }
            match modules::list_docker_containers(all).await {
                Ok(list) => (list, None),
                Err(e) => (Vec::new(), Some(e)),
            }
        },
        |s: &mut State, (containers, error)| {
            s.docker.loading = false;
            s.docker.loaded = true;
            s.docker.containers = containers;
            s.docker.error = error;
        },
    );
}

pub fn refresh_tunnels() {
    bridge::blocking(
        || (modules::get_all_active_tunnels(), modules::get_tunnel_history(Some(15))),
        |s: &mut State, (active, history)| {
            s.tunnel.active = active;
            s.tunnel.history = history;
            s.tunnel.loaded = true;
        },
    );
}

/// Poll running servers every two seconds, and the watched project's log while it is open.
fn start_poller() {
    bridge::spawn(async {
        loop {
            tokio::time::sleep(Duration::from_secs(2)).await;
            let servers = service::running_servers();
            let watched = WATCHED.lock().ok().and_then(|w| w.clone());
            let log = match watched {
                Some((_, name)) => Some(service::server_log(&name, 300).await),
                None => None,
            };
            bridge::apply_if(move |s| {
                let mut changed = false;
                if s.servers != servers {
                    s.servers = servers;
                    changed = true;
                }
                if let Some(lines) = log {
                    if matches!(s.page, Page::Project(_)) && s.detail_log != lines {
                        s.detail_log = lines;
                        changed = true;
                    }
                }
                changed
            });
        }
    });
}

// ── actions ─────────────────────────────────────────────────────────────────────────────────

pub fn start_server(s: &mut State, path: &str) {
    let Some(project) = s.project(path).cloned() else { return };
    let key = format!("server:{path}");
    if !s.busy.insert(key.clone()) {
        return;
    }
    bridge::run(
        async move { service::start_project(&project).await },
        move |s: &mut State, result| {
            s.busy.remove(&key);
            match result {
                Ok(info) => {
                    s.servers.retain(|x| x.project_path != info.project_path);
                    s.servers.push(info);
                    let msg = tr(s.lang, "n.started");
                    s.notify(msg, Tone::Ok);
                }
                Err(e) => {
                    let msg = format!("{}: {e}", tr(s.lang, "proj.start_failed"));
                    s.notify(msg, Tone::Danger);
                }
            }
        },
    );
}

pub fn stop_server(s: &mut State, path: &str) {
    let Some(project_type) = s.project(path).map(|p| p.project_type.clone()) else { return };
    let key = format!("server:{path}");
    if !s.busy.insert(key.clone()) {
        return;
    }
    let path = path.to_string();
    bridge::run(
        {
            let path = path.clone();
            async move { service::stop_project(&path, &project_type).await }
        },
        move |s: &mut State, result| {
            s.busy.remove(&key);
            match result {
                Ok(()) => {
                    s.servers.retain(|x| x.project_path != path);
                    let msg = tr(s.lang, "n.stopped");
                    s.notify(msg, Tone::Neutral);
                }
                Err(e) => s.notify(e, Tone::Danger),
            }
        },
    );
}

pub fn restart_server(s: &mut State, path: &str) {
    let Some(project) = s.project(path).cloned() else { return };
    let key = format!("server:{path}");
    if !s.busy.insert(key.clone()) {
        return;
    }
    bridge::run(
        async move {
            service::stop_project(&project.path, &project.project_type).await?;
            tokio::time::sleep(Duration::from_millis(500)).await;
            service::start_project(&project).await
        },
        move |s: &mut State, result| {
            s.busy.remove(&key);
            match result {
                Ok(info) => {
                    s.servers.retain(|x| x.project_path != info.project_path);
                    s.servers.push(info);
                    let msg = tr(s.lang, "n.started");
                    s.notify(msg, Tone::Ok);
                }
                Err(e) => s.notify(e, Tone::Danger),
            }
        },
    );
}

pub fn delete_project(s: &mut State, path: &str, delete_files: bool) {
    let Some(project_type) = s.project(path).map(|p| p.project_type.clone()) else { return };
    let path = path.to_string();
    bridge::run(
        {
            let path = path.clone();
            async move {
                let _ = service::stop_project(&path, &project_type).await;
                core::remove_project(path, delete_files)
            }
        },
        move |s: &mut State, result: Result<(), String>| match result {
            Ok(()) => {
                s.projects.retain(|p| p.path != path);
                s.servers.retain(|x| x.project_path != path);
                if matches!(&s.page, Page::Project(p) if *p == path) {
                    go(s, Page::Projects);
                }
                let msg = tr(s.lang, "n.deleted");
                s.notify(msg, Tone::Neutral);
            }
            Err(e) => s.notify(e, Tone::Danger),
        },
    );
}

pub fn save_config(s: &mut State) {
    let cfg = s.cfg.clone();
    bridge::blocking(move || core::save_user_config(cfg), |s: &mut State, r: Result<(), String>| {
        if let Err(e) = r {
            s.notify(e, Tone::Danger);
        }
    });
}

// ── opening things on the desktop ───────────────────────────────────────────────────────────

fn opener() -> &'static str {
    if cfg!(target_os = "windows") {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    }
}

/// Open a folder or URL with the system's default handler.
pub fn open_external(target: &str) {
    let target = target.to_string();
    bridge::spawn(async move {
        let _ = tokio::process::Command::new(opener())
            .arg(&target)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn();
    });
}
