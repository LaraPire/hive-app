use crate::events::EventSink;
mod api;
mod container;
mod desktop;
mod linux;
mod models;
mod provider;

pub use container::*;
pub use models::*;
pub use provider::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DockerInfo {
    pub installed: bool,
    pub version: Option<String>,
    pub daemon_running: bool,
    pub compose_available: bool,
    pub compose_version: Option<String>,
}
pub fn detect_docker() -> DockerInfo {
    let provider = DockerProvider::new();
    provider.detect()
}
pub fn get_docker_install_url() -> String {
    let os = std::env::consts::OS;
    match os {
        "windows" => "https://docs.docker.com/desktop/setup/install/windows-install/".to_string(),
        "macos" => "https://docs.docker.com/desktop/setup/install/mac-install/".to_string(),
        _ => "https://docs.docker.com/engine/install/".to_string(),
    }
}
pub async fn install_docker_linux(window: EventSink) -> Result<String, String> {
    if std::env::consts::OS != "linux" {
        return Err("This command is only for Linux".to_string());
    }

    let provider = DockerProvider::new();
    provider.install_linux(window).await
}
