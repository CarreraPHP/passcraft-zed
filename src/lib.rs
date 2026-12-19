// Passcraft for Zed: the Zed side of a Passcraft course.
//
// A Zed extension can't draw panels or run a terminal of its own, so the work is done by the
// Passcraft host (host/), a Node program that Zed starts as a language server for the course's
// files. The host runs the course's app, checks and commands, opens files in Zed, and serves the
// Passcraft panel (the site's Task beside the Preview and the terminal) in the learner's browser.
//
// This file only finds or downloads the host and tells Zed how to start it:
//   1. `lsp.passcraft.binary.path` in Zed's settings: that command, as given (development).
//   2. `lsp.passcraft.settings.host`: a host/server.js on this machine, run with Zed's own Node.
//   3. Otherwise the host that matches this extension's version, downloaded once from
//      https://passcraft.dev/zed/ and run with Zed's own Node.
use std::fs;
use zed_extension_api::{self as zed, serde_json, settings::LspSettings, LanguageServerId, Result};

const SITE: &str = "https://passcraft.dev";
const VERSION: &str = env!("CARGO_PKG_VERSION");

struct Passcraft {
    /// The downloaded host's server.js, once known to be there.
    host: Option<String>,
}

impl Passcraft {
    fn host_dir() -> String {
        format!("passcraft-host-{VERSION}")
    }

    /// The downloaded host for this version, fetching it the first time.
    fn downloaded_host(&mut self, id: &LanguageServerId) -> Result<String> {
        if let Some(path) = &self.host {
            if fs::metadata(path).is_ok() {
                return Ok(path.clone());
            }
        }
        let dir = Self::host_dir();
        let entry = format!("{dir}/server.js");
        if fs::metadata(&entry).is_err() {
            zed::set_language_server_installation_status(id, &zed::LanguageServerInstallationStatus::Downloading);
            let url = format!("{SITE}/zed/passcraft-host-{VERSION}.tar.gz");
            let downloaded = zed::download_file(&url, &dir, zed::DownloadedFileType::GzipTar)
                .map_err(|e| format!("Couldn't download the Passcraft host from {url}: {e}. Check your connection, then run \"editor: restart language server\"."))
                .and_then(|_| {
                    if fs::metadata(&entry).is_ok() {
                        Ok(())
                    } else {
                        Err(format!("The Passcraft host from {url} has no server.js."))
                    }
                });
            if let Err(message) = downloaded {
                // Shown in Zed's language server status, not only in its log. A partial download
                // would look installed next time: remove it.
                fs::remove_dir_all(&dir).ok();
                zed::set_language_server_installation_status(id, &zed::LanguageServerInstallationStatus::Failed(message.clone()));
                return Err(message);
            }
            // Older hosts: only this version's is used.
            if let Ok(entries) = fs::read_dir(".") {
                for e in entries.flatten() {
                    let name = e.file_name().to_string_lossy().to_string();
                    if name.starts_with("passcraft-host-") && name != dir {
                        fs::remove_dir_all(e.path()).ok();
                    }
                }
            }
            zed::set_language_server_installation_status(id, &zed::LanguageServerInstallationStatus::None);
        }
        let full = std::env::current_dir()
            .map_err(|e| e.to_string())?
            .join(&entry)
            .to_string_lossy()
            .to_string();
        self.host = Some(full.clone());
        Ok(full)
    }
}

impl zed::Extension for Passcraft {
    fn new() -> Self {
        Passcraft { host: None }
    }

    fn language_server_command(&mut self, id: &LanguageServerId, worktree: &zed::Worktree) -> Result<zed::Command> {
        let lsp = LspSettings::for_worktree("passcraft", worktree).unwrap_or_default();
        // The learner's own shell environment: their PATH finds their Node, npm, cargo and zed.
        let mut env = worktree.shell_env();
        env.push(("PASSCRAFT_EDITOR_VERSION".into(), VERSION.into()));
        if let Some(binary) = lsp.binary {
            if let Some(path) = binary.path {
                if let Some(extra) = binary.env {
                    env.extend(extra);
                }
                return Ok(zed::Command { command: path, args: binary.arguments.unwrap_or_default(), env });
            }
        }
        let local = lsp
            .settings
            .as_ref()
            .and_then(|s| s.get("host"))
            .and_then(|h| h.as_str())
            .filter(|h| !h.is_empty())
            .map(str::to_string);
        let script = match local {
            Some(path) => path,
            None => self.downloaded_host(id)?,
        };
        Ok(zed::Command { command: zed::node_binary_path()?, args: vec![script, "--stdio".into()], env })
    }

    fn language_server_initialization_options(&mut self, _id: &LanguageServerId, worktree: &zed::Worktree) -> Result<Option<serde_json::Value>> {
        Ok(Some(settings(worktree)))
    }

    fn language_server_workspace_configuration(&mut self, _id: &LanguageServerId, worktree: &zed::Worktree) -> Result<Option<serde_json::Value>> {
        Ok(Some(serde_json::json!({ "passcraft": settings(worktree) })))
    }
}

/// `lsp.passcraft.settings` from Zed's settings: server, projectsFolder, nodePath, rustPath,
/// startDevServer, openPanelOnStartup, zedPath.
fn settings(worktree: &zed::Worktree) -> serde_json::Value {
    LspSettings::for_worktree("passcraft", worktree)
        .ok()
        .and_then(|s| s.settings)
        .unwrap_or_else(|| serde_json::json!({}))
}

zed::register_extension!(Passcraft);
