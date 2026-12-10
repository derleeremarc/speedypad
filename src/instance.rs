//! Nur ein SpeedyPad-Fenster: Ein zweiter Start schickt seine Dateien an das laufende
//! Fenster (dort neue Tabs) und beendet sich. Verbindung über 127.0.0.1 mit Zufalls-Token.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

static INBOX: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());
static CTX: OnceLock<egui::Context> = OnceLock::new();

fn info_file() -> Option<PathBuf> {
    // Windows: %LOCALAPPDATA%\SpeedyPad; macOS/Linux: Laufzeitordner (nur für diesen Benutzer)
    #[cfg(windows)]
    let dir = std::env::var_os("LOCALAPPDATA").map(PathBuf::from)?.join("SpeedyPad");
    #[cfg(not(windows))]
    let dir = std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("TMPDIR").map(PathBuf::from))
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache")))?
        .join(format!("speedypad-{}", user_id()));
    std::fs::create_dir_all(&dir).ok()?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700));
    }
    Some(dir.join("instance.txt"))
}

#[cfg(not(windows))]
fn user_id() -> String {
    std::env::var("USER").unwrap_or_default()
}

/// Dateien an eine laufende Instanz senden. `true` = erledigt, dieser Prozess kann enden.
pub fn forward(files: &[PathBuf]) -> bool {
    let Some(f) = info_file() else { return false };
    let Ok(content) = std::fs::read_to_string(&f) else { return false };
    let mut parts = content.split_whitespace();
    let (Some(port), Some(token), Some(pid)) = (parts.next(), parts.next(), parts.next()) else { return false };
    let (Ok(port), Ok(pid)) = (port.parse::<u16>(), pid.parse::<u32>()) else { return false };
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let Ok(mut s) = TcpStream::connect_timeout(&addr, Duration::from_millis(400)) else { return false };
    crate::winsys::allow_foreground(pid);
    let mut msg = format!("{token}\n");
    for p in files {
        let abs = std::path::absolute(p).unwrap_or_else(|_| p.clone());
        msg.push_str(&abs.display().to_string());
        msg.push('\n');
    }
    let _ = s.set_write_timeout(Some(Duration::from_secs(2)));
    if s.write_all(msg.as_bytes()).is_err() {
        return false;
    }
    let _ = s.shutdown(std::net::Shutdown::Write);
    let mut ack = [0u8; 2];
    let _ = s.set_read_timeout(Some(Duration::from_secs(2)));
    matches!(s.read(&mut ack), Ok(n) if n >= 2 && &ack == b"OK")
}

/// Als erste Instanz auf weitere Starts lauschen.
pub fn listen() {
    let Some(f) = info_file() else { return };
    let Ok(listener) = TcpListener::bind(("127.0.0.1", 0)) else { return };
    let Ok(port) = listener.local_addr().map(|a| a.port()) else { return };
    let token = format!(
        "{:x}{:x}",
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0),
        std::process::id() as u64 * 0x9E37_79B9
    );
    if std::fs::write(&f, format!("{port} {token} {}", std::process::id())).is_err() {
        return;
    }
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
            let mut buf = String::new();
            if (&mut stream).take(256 * 1024).read_to_string(&mut buf).is_err() {
                continue;
            }
            let mut lines = buf.lines();
            if lines.next() != Some(token.as_str()) {
                continue;
            }
            let _ = stream.write_all(b"OK");
            deliver(lines.filter(|l| !l.trim().is_empty()).map(|l| PathBuf::from(l.trim())).collect());
        }
    });
}

/// Dateien als Tabs öffnen und das Fenster nach vorne holen (auch für den Finder unter macOS).
pub fn deliver(paths: Vec<PathBuf>) {
    {
        let mut inbox = INBOX.lock().unwrap_or_else(|e| e.into_inner());
        inbox.extend(paths);
        // Leere Liste = nur nach vorne holen; als Marker ein leerer Pfad
        if inbox.is_empty() {
            inbox.push(PathBuf::new());
        }
    }
    crate::winsys::bring_to_front();
    if let Some(ctx) = CTX.get() {
        #[cfg(not(windows))]
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        }
        ctx.request_repaint();
    }
}

pub fn set_context(ctx: &egui::Context) {
    let _ = CTX.set(ctx.clone());
}

/// Von anderen Starts übergebene Dateien abholen (leerer Pfad = nur Fokus).
pub fn take() -> Vec<PathBuf> {
    std::mem::take(&mut *INBOX.lock().unwrap_or_else(|e| e.into_inner()))
}
