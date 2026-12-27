// SPDX-License-Identifier: GPL-3.0-only

//! Everything that touches the system: finding out whether a receiver runs,
//! and starting or stopping one through AirPlay Receiver's own commands.

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use serde_json::Value;
use tokio::process::Command;

const UNIT: &str = "airplay-receiver.service";
const COMMAND_TIMEOUT: Duration = Duration::from_secs(30);

/// What the background service (systemd user unit) is doing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Service {
    #[default]
    Inactive,
    /// Starting, stopping, or waiting to restart after a crash.
    Changing,
    Active,
    Failed,
}

impl Service {
    fn parse(state: &str) -> Self {
        match state.trim() {
            "active" => Self::Active,
            "activating" | "deactivating" | "reloading" => Self::Changing,
            "failed" => Self::Failed,
            _ => Self::Inactive,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Status {
    /// A `uxplay` process exists, whoever started it.
    pub uxplay: bool,
    pub service: Service,
    pub settings: Settings,
    pub installed: bool,
}

impl Status {
    /// Whether there is a receiver to stop.
    pub fn is_on(&self) -> bool {
        self.uxplay || matches!(self.service, Service::Active | Service::Changing)
    }

    pub fn summary(&self) -> String {
        let name = &self.settings.name;
        if !self.installed {
            "AirPlay Receiver isn't installed".into()
        } else if self.service == Service::Active {
            format!("On. Your devices see “{name}”")
        } else if self.service == Service::Changing {
            "Working on it…".into()
        } else if self.uxplay {
            "Running from the app or a terminal".into()
        } else if self.service == Service::Failed {
            "The receiver stopped with an error. Open the app to check its settings".into()
        } else {
            format!("Off. Your devices will see “{name}”")
        }
    }
}

/// The part of the app's settings.json the applet needs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    pub name: String,
    pub wants_password: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            name: "AirPlay".into(),
            wants_password: false,
        }
    }
}

impl Settings {
    /// Missing or damaged settings mean defaults, as in the app.
    fn parse(json: &str) -> Self {
        let data: Value = serde_json::from_str(json).unwrap_or_default();
        let mut settings = Self::default();
        if let Some(name) = data["name"].as_str().map(str::trim)
            && !name.is_empty()
        {
            settings.name = name.into();
        }
        settings.wants_password =
            data["mode"] == "locked" || data["require_password"] == Value::Bool(true);
        settings
    }

    fn load() -> Self {
        let text = std::fs::read_to_string(config_dir().join("settings.json"));
        Self::parse(&text.unwrap_or_default())
    }
}

fn home() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_default()
}

fn config_dir() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .filter(|dir| !dir.is_empty())
        .map_or_else(|| home().join(".config"), PathBuf::from)
        .join("airplay-receiver")
}

/// Find one of AirPlay Receiver's commands: next to the applet, on PATH, or in
/// ~/.local/bin, which the panel's PATH doesn't always include.
fn find_program(name: &str) -> Option<PathBuf> {
    let beside = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf));
    let path = std::env::var_os("PATH").unwrap_or_default();
    beside
        .into_iter()
        .chain(std::env::split_paths(&path))
        .chain([home().join(".local/bin")])
        .map(|dir| dir.join(name))
        .find(|file| file.is_file())
}

/// Same test as `pgrep -x uxplay`, without starting a process every few seconds.
pub fn uxplay_running() -> bool {
    let Ok(entries) = std::fs::read_dir("/proc") else {
        return false;
    };
    entries.flatten().any(|entry| {
        entry.file_name().as_encoded_bytes()[0].is_ascii_digit()
            && std::fs::read(entry.path().join("comm")).is_ok_and(|comm| comm == b"uxplay\n")
    })
}

pub async fn status() -> Status {
    let service = Command::new("systemctl")
        .args(["--user", "show", UNIT, "--property=ActiveState", "--value"])
        .stdin(Stdio::null())
        .output()
        .await
        .map(|out| Service::parse(&String::from_utf8_lossy(&out.stdout)))
        .unwrap_or_default();
    Status {
        uxplay: uxplay_running(),
        service,
        settings: Settings::load(),
        installed: find_program("airplay-receiver-service").is_some(),
    }
}

async fn run(program: &str, arg: &str) -> Result<(), String> {
    let path = find_program(program).ok_or_else(|| format!("{program} is not installed"))?;
    let output = Command::new(path)
        .arg(arg)
        .stdin(Stdio::null())
        .kill_on_drop(true)
        .output();
    let output = tokio::time::timeout(COMMAND_TIMEOUT, output)
        .await
        .map_err(|_| format!("{program} took too long"))?
        .map_err(|e| e.to_string())?;
    if output.status.success() {
        return Ok(());
    }
    let stderr = String::from_utf8_lossy(&output.stderr);
    let last = stderr.trim().lines().last().unwrap_or("unknown error");
    Err(last.trim_start_matches("error: ").to_owned())
}

/// Start the background receiver with the settings saved in the app.
pub async fn start() -> Result<(), String> {
    // In audio-only mode the service would start without a password if none is
    // stored for it, so check here rather than open the receiver to everyone.
    if Settings::load().wants_password {
        let stored = std::fs::metadata(config_dir().join("service-password"));
        if !stored.is_ok_and(|file| file.len() > 0) {
            return Err(
                "Your settings ask for a password. Open the app to enter it, \
                        then start the receiver there"
                    .into(),
            );
        }
    }
    run("airplay-receiver-service", "start").await
}

/// Stop the receiver, whether it runs in the background, the app or a terminal.
pub async fn stop() -> Result<(), String> {
    run("airplay-receiver", "stop").await
}

/// Open the app's window. The token lets it take focus on Wayland.
pub async fn open_app(token: Option<String>) -> Result<(), String> {
    let path = find_program("airplay-receiver-gui")
        .ok_or_else(|| "airplay-receiver-gui is not installed".to_owned())?;
    let mut command = Command::new(path);
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        // These belong to the applet's own connection to the panel.
        .env_remove("WAYLAND_SOCKET")
        .env_remove("X_PRIVILEGED_WAYLAND_SOCKET")
        .process_group(0);
    if let Some(token) = token {
        command.env("XDG_ACTIVATION_TOKEN", &token);
        command.env("DESKTOP_STARTUP_ID", token);
    }
    // Dropping the handle leaves the app running; tokio reaps it when it exits.
    command.spawn().map(drop).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn status(uxplay: bool, service: Service) -> Status {
        Status {
            uxplay,
            service,
            settings: Settings::default(),
            installed: true,
        }
    }

    #[test]
    fn settings_fall_back_to_defaults() {
        for json in [
            "",
            "not json",
            "[]",
            "{}",
            r#"{"name": "  "}"#,
            r#"{"name": 5}"#,
        ] {
            assert_eq!(Settings::parse(json), Settings::default(), "{json}");
        }
    }

    #[test]
    fn settings_read_name_and_password_requirement() {
        let s = Settings::parse(r#"{"name": " Den TV ", "mode": "locked"}"#);
        assert_eq!(s.name, "Den TV");
        assert!(s.wants_password);
        assert!(Settings::parse(r#"{"mode": "audio", "require_password": true}"#).wants_password);
        assert!(!Settings::parse(r#"{"mode": "open", "require_password": false}"#).wants_password);
    }

    #[test]
    fn service_states() {
        assert_eq!(Service::parse("active\n"), Service::Active);
        assert_eq!(Service::parse("activating\n"), Service::Changing);
        assert_eq!(Service::parse("failed\n"), Service::Failed);
        assert_eq!(Service::parse("inactive\n"), Service::Inactive);
        assert_eq!(Service::parse(""), Service::Inactive);
    }

    #[test]
    fn on_for_any_receiver() {
        assert!(status(true, Service::Inactive).is_on());
        assert!(status(true, Service::Failed).is_on());
        assert!(status(false, Service::Changing).is_on());
        assert!(!status(false, Service::Inactive).is_on());
        assert!(!status(false, Service::Failed).is_on());
    }

    #[test]
    fn summary_prefers_a_running_receiver_over_an_old_failure() {
        assert!(status(true, Service::Failed).summary().contains("terminal"));
        assert!(status(false, Service::Failed).summary().contains("error"));
    }
}
