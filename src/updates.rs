//! Optional release discovery. Never runs the downloaded installer or uses a URL supplied by the server.
use serde::Deserialize;
const BASE: &str = "https://www.nexsys.nl/simplecad/";
fn numbers(v: &str) -> Option<[u16; 3]> {
    let parts = v
        .split('.')
        .map(|s| {
            let n = s.parse::<u16>().ok()?;
            (s == n.to_string()).then_some(n)
        })
        .collect::<Option<Vec<_>>>()?;
    parts.try_into().ok()
}
fn link(v: &str) -> String {
    format!("{BASE}downloads/SimpleCAD-{v}-win-x64.msi")
}
fn available(data: &[u8], current: &str) -> Option<String> {
    #[derive(Deserialize)]
    struct Release {
        version: String,
        download_url: String,
        sha256: String,
    }
    if data.len() > 16384 {
        return None;
    }
    let r: Release = serde_json::from_slice(data).ok()?;
    if numbers(&r.version)? > numbers(current)?
        && r.download_url == link(&r.version)
        && r.sha256.len() == 64
        && r.sha256.bytes().all(|b| b.is_ascii_hexdigit())
    {
        Some(r.version)
    } else {
        None
    }
}
#[cfg(windows)]
mod client {
    use super::*;
    use crate::palette::text;
    use eframe::egui::{Context, Ui};
    use std::{
        io::Read,
        os::windows::process::CommandExt,
        path::PathBuf,
        process::{Command, Stdio},
        sync::mpsc,
        time::{Duration, Instant},
    };
    #[derive(Default)]
    pub(crate) struct Updates {
        next: Option<Instant>,
        rx: Option<mpsc::Receiver<Option<String>>>,
        version: Option<String>,
        off: bool,
        init: bool,
    }
    fn preference() -> Option<PathBuf> {
        Some(
            PathBuf::from(std::env::var_os("LOCALAPPDATA")?)
                .join("SimpleCAD/settings/no-update-check"),
        )
    }
    fn system() -> Option<PathBuf> {
        Some(PathBuf::from(std::env::var_os("SystemRoot")?))
    }
    fn fetch() -> Option<String> {
        let mut proc = Command::new(system()?.join("System32/curl.exe"))
            .creation_flags(0x08000000)
            .args([
                "-q",
                "--fail",
                "--silent",
                "--proto",
                "=https",
                "--connect-timeout",
                "4",
                "--max-time",
                "8",
                "--max-filesize",
                "16384",
                "https://www.nexsys.nl/simplecad/update.json",
            ])
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .stdout(Stdio::piped())
            .spawn()
            .ok()?;
        let mut data = Vec::new();
        let ok = proc
            .stdout
            .take()?
            .take(16385)
            .read_to_end(&mut data)
            .is_ok();
        if !ok || data.len() > 16384 {
            let _ = proc.kill();
        }
        if !proc.wait().ok()?.success() || !ok {
            return None;
        }
        available(&data, env!("CARGO_PKG_VERSION"))
    }
    impl Updates {
        pub fn tick(&mut self, ctx: &Context) {
            if !self.init {
                self.off = preference().is_some_and(|p| p.is_file());
                self.init = true;
            }
            if self.off {
                return;
            }
            if let Some(rx) = &self.rx {
                match rx.try_recv() {
                    Ok(v) => {
                        self.version = v;
                        self.rx = None
                    }
                    Err(mpsc::TryRecvError::Disconnected) => self.rx = None,
                    _ => {}
                }
            }
            let now = Instant::now();
            if self.rx.is_none() && self.next.is_none_or(|n| now >= n) {
                let (tx, rx) = mpsc::channel();
                self.rx = Some(rx);
                self.next = Some(now + Duration::from_secs(86400));
                let ctx = ctx.clone();
                std::thread::spawn(move || {
                    let _ = tx.send(fetch());
                    ctx.request_repaint();
                });
            }
            if let Some(n) = self.next {
                ctx.request_repaint_after(n.saturating_duration_since(now));
            }
        }
        pub fn settings(&mut self, ui: &mut Ui, msg: &mut String) {
            let mut on = !self.off;
            if ui.checkbox(&mut on, text("updates_auto")).changed() {
                let save = || -> Option<()> {
                    let p = preference()?;
                    if on {
                        if p.exists() {
                            std::fs::remove_file(p).ok()?
                        }
                    } else {
                        std::fs::create_dir_all(p.parent()?).ok()?;
                        std::fs::write(p, b"off").ok()?;
                    }
                    Some(())
                };
                if save().is_some() {
                    self.off = !on;
                    self.next = None;
                    self.version = None;
                    self.rx = None;
                } else {
                    *msg = text("updates_pref_error").into();
                }
            }
        }
        pub fn status(&self, ui: &mut Ui, msg: &mut String) {
            if let Some(v) = &self.version {
                if ui
                    .link(format!(
                        "{} {v} – {}",
                        text("update_available"),
                        text("download")
                    ))
                    .clicked()
                {
                    if system()
                        .and_then(|p| {
                            Command::new(p.join("explorer.exe"))
                                .arg(link(v))
                                .spawn()
                                .ok()
                        })
                        .is_none()
                    {
                        *msg = text("update_browser_error").into();
                    }
                }
            }
        }
    }
}
#[cfg(windows)]
pub(crate) use client::Updates;
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_newer_official_windows_release() {
        let r = |v: &str, url: String| {
            serde_json::to_vec(
                &serde_json::json!({"version":v,"download_url":url,"sha256":"f".repeat(64)}),
            )
            .unwrap()
        };
        assert_eq!(
            available(&r("0.10.0", link("0.10.0")), "0.9.0").as_deref(),
            Some("0.10.0")
        );
        for v in ["0.9.0", "0.8.4", "01.2.3", "1.0", "1.2.3/bad"] {
            assert!(available(&r(v, link(v)), "0.9.0").is_none());
        }
        assert!(available(&r("1.0.0", "https://example.org/file".into()), "0.1.0").is_none());
        assert!(available(b"offline", "0.1.0").is_none());
    }
}
