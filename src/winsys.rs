//! Systemintegration: Standardprogramm, Explorer/Finder, Drucken, Skripte ausführen, Fenster nach vorne holen.

#[cfg(windows)]
pub const PROG_ID: &str = "SpeedyPad.Text";
#[cfg(windows)]
pub const APP_REG_NAME: &str = "SpeedyPad";

#[cfg(windows)]
mod imp {
    use windows::core::{HSTRING, PCWSTR};
    use windows::Win32::Foundation::ERROR_SUCCESS;
    use windows::Win32::System::Registry::*;
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::{SW_HIDE, SW_SHOWNORMAL};

    fn reg_string(root: HKEY, key: &str, value: &str) -> Option<String> {
        let (k, v) = (HSTRING::from(key), HSTRING::from(value));
        let mut buf = vec![0u16; 512];
        let mut len = (buf.len() * 2) as u32;
        let r = unsafe { RegGetValueW(root, &k, &v, RRF_RT_REG_SZ, None, Some(buf.as_mut_ptr() as *mut _), Some(&mut len)) };
        if r != ERROR_SUCCESS {
            return None;
        }
        let n = (len as usize / 2).saturating_sub(1);
        Some(String::from_utf16_lossy(&buf[..n]))
    }

    fn shell(verb: &str, target: &str, args: Option<&str>, show: windows::Win32::UI::WindowsAndMessaging::SHOW_WINDOW_CMD) -> bool {
        let t = HSTRING::from(target);
        let a = args.map(HSTRING::from);
        let r = unsafe {
            ShellExecuteW(
                None,
                &HSTRING::from(verb),
                &t,
                a.as_ref().map(|a| PCWSTR(a.as_ptr())).unwrap_or(PCWSTR::null()),
                PCWSTR::null(),
                show,
            )
        };
        r.0 as isize > 32
    }

    #[allow(dead_code)]
    pub fn shell_open(target: &str) {
        shell("open", target, None, SW_SHOWNORMAL);
    }

    pub fn open_default_settings() {
        let name = super::APP_REG_NAME;
        let uri = if reg_string(HKEY_LOCAL_MACHINE, "Software\\RegisteredApplications", name).is_some() {
            format!("ms-settings:defaultapps?registeredAppMachine={name}")
        } else if reg_string(HKEY_CURRENT_USER, "Software\\RegisteredApplications", name).is_some() {
            format!("ms-settings:defaultapps?registeredAppUser={name}")
        } else {
            "ms-settings:defaultapps".to_string()
        };
        shell_open(&uri);
    }

    /// Ist SpeedyPad das Standardprogramm für .txt?
    pub fn is_default() -> bool {
        const BASE: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\FileExts\\.txt\\";
        let prog = reg_string(HKEY_CURRENT_USER, &format!("{BASE}UserChoiceLatest\\ProgId"), "ProgId")
            .or_else(|| reg_string(HKEY_CURRENT_USER, &format!("{BASE}UserChoice"), "ProgId"));
        prog.map(|p| p.eq_ignore_ascii_case(super::PROG_ID)).unwrap_or(false)
    }

    pub fn show_in_folder(p: &std::path::Path) {
        shell("open", "explorer.exe", Some(&format!("/select,\"{}\"", p.display())), SW_SHOWNORMAL);
    }

    /// Drucken über den Windows-Editor (zeigt den Druckerdialog nicht, nimmt den Standarddrucker).
    pub fn print_file(p: &std::path::Path) -> bool {
        shell("open", "notepad.exe", Some(&format!("/p \"{}\"", p.display())), SW_HIDE)
    }

    /// Skript in einem neuen Konsolenfenster im Ordner der Datei starten; das Fenster bleibt
    /// danach offen, damit die Ausgabe lesbar ist.
    pub fn run_script(p: &std::path::Path) -> std::io::Result<()> {
        use std::os::windows::process::CommandExt;
        const CREATE_NEW_CONSOLE: u32 = 0x0000_0010;
        let ps1 = p.extension().is_some_and(|e| e.eq_ignore_ascii_case("ps1"));
        let mut cmd = if ps1 {
            let mut c = std::process::Command::new("powershell.exe");
            c.args(["-NoExit", "-NoProfile", "-ExecutionPolicy", "Bypass", "-File"]).arg(p);
            c
        } else {
            // cmd entfernt bei /k das äusserste Anführungszeichenpaar – daher doppelt
            let mut c = std::process::Command::new("cmd.exe");
            c.raw_arg(format!("/k \"\"{}\"\"", p.display()));
            c
        };
        if let Some(dir) = p.parent() {
            cmd.current_dir(dir);
        }
        cmd.creation_flags(CREATE_NEW_CONSOLE).spawn().map(|_| ())
    }

    /// Hauptfenster dieses Prozesses nach vorne holen (auch aus minimiertem Zustand).
    pub fn bring_to_front() {
        use windows::core::BOOL;
        use windows::Win32::Foundation::{HWND, LPARAM};
        use windows::Win32::UI::WindowsAndMessaging::*;

        unsafe extern "system" fn find(hwnd: HWND, lp: LPARAM) -> BOOL {
            let mut pid = 0u32;
            unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
            let visible = unsafe { IsWindowVisible(hwnd) }.as_bool();
            let owner = unsafe { GetWindow(hwnd, GW_OWNER) }.unwrap_or_default();
            // winit legt ein (als sichtbar gemeldetes) Hilfsfenster „Winit Thread Event Target“ an –
            // nur das echte Hauptfenster mit Titelleiste und Titel nehmen.
            let style = unsafe { GetWindowLongW(hwnd, GWL_STYLE) } as u32;
            let has_caption = style & WS_CAPTION.0 == WS_CAPTION.0;
            let has_title = unsafe { GetWindowTextLengthW(hwnd) } > 0;
            if pid == std::process::id() && visible && owner.is_invalid() && has_caption && has_title {
                unsafe { *(lp.0 as *mut HWND) = hwnd };
                return BOOL(0);
            }
            BOOL(1)
        }

        let mut found = HWND::default();
        unsafe {
            let _ = EnumWindows(Some(find), LPARAM(&mut found as *mut HWND as isize));
            if found.is_invalid() {
                return;
            }
            if IsIconic(found).as_bool() {
                let _ = ShowWindow(found, SW_RESTORE);
            }
            let _ = SetForegroundWindow(found);
        }
    }

    pub fn allow_foreground(pid: u32) {
        unsafe {
            let _ = windows::Win32::UI::WindowsAndMessaging::AllowSetForegroundWindow(pid);
        }
    }
}

#[cfg(windows)]
pub use imp::*;

#[cfg(not(windows))]
mod imp_other {
    use std::path::Path;
    use std::process::Command;

    /// Datei oder Adresse mit dem Standardprogramm öffnen
    #[allow(dead_code)]
    pub fn shell_open(target: &str) {
        let opener = if cfg!(target_os = "macos") { "open" } else { "xdg-open" };
        let _ = Command::new(opener).arg(target).spawn();
    }

    /// Datei im Finder bzw. Dateimanager markieren
    pub fn show_in_folder(p: &Path) {
        #[cfg(target_os = "macos")]
        {
            let _ = Command::new("open").arg("-R").arg(p).spawn();
        }
        #[cfg(not(target_os = "macos"))]
        {
            // Dateimanager-Schnittstelle (Nautilus, Dolphin, Nemo …), sonst nur den Ordner öffnen
            let uri = format!("file://{}", super::uri_path(p));
            let ok = Command::new("dbus-send")
                .args([
                    "--session",
                    "--print-reply",
                    "--dest=org.freedesktop.FileManager1",
                    "/org/freedesktop/FileManager1",
                    "org.freedesktop.FileManager1.ShowItems",
                    &format!("array:string:{uri}"),
                    "string:",
                ])
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false);
            if !ok {
                if let Some(dir) = p.parent() {
                    let _ = Command::new("xdg-open").arg(dir).spawn();
                }
            }
        }
    }

    /// Drucken auf dem Standarddrucker über CUPS (`lp`, wie unter Windows ohne Dialog)
    pub fn print_file(p: &Path) -> bool {
        let title = p.file_name().map(|n| n.to_string_lossy().trim_start_matches("SpeedyPad-").to_string()).unwrap_or_default();
        Command::new("lp").args(["-t", &title]).arg(p).output().map(|o| o.status.success()).unwrap_or(false)
    }

    /// Skript in einem neuen Terminalfenster im Ordner der Datei starten; das Fenster bleibt offen.
    pub fn run_script(p: &Path) -> std::io::Result<()> {
        let dir = p.parent().unwrap_or(Path::new("."));
        let interp = match p.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).as_deref() {
            Some("py") => "python3",
            Some("zsh") => "zsh",
            _ => "bash",
        };
        #[cfg(target_os = "macos")]
        {
            // Terminal führt .command-Dateien selbst aus – ohne Berechtigung „Automation“
            use std::os::unix::fs::PermissionsExt;
            let q = |s: &str| format!("'{}'", s.replace('\'', "'\\''"));
            let launcher = std::env::temp_dir().join(format!("SpeedyPad-{}.command", std::process::id()));
            let body = format!(
                "#!/bin/bash\nrm -f {me}\ncd {dir} || exit 1\nclear\n{interp} {file}\necho\nexec \"${{SHELL:-/bin/zsh}}\" -l\n",
                me = q(&launcher.display().to_string()),
                dir = q(&dir.display().to_string()),
                file = q(&p.display().to_string()),
            );
            std::fs::write(&launcher, body)?;
            std::fs::set_permissions(&launcher, std::fs::Permissions::from_mode(0o700))?;
            let st = Command::new("open").args(["-a", "Terminal"]).arg(&launcher).status()?;
            if st.success() {
                Ok(())
            } else {
                Err(std::io::Error::other("Terminal"))
            }
        }
        #[cfg(not(target_os = "macos"))]
        {
            // "$0" = Interpreter, "$1" = Skript; danach eine Shell, damit die Ausgabe lesbar bleibt
            let script = "\"$0\" \"$1\"; echo; exec \"${SHELL:-bash}\"";
            let attempts: [(&str, &[&str]); 6] = [
                ("x-terminal-emulator", &["-e"]),
                ("gnome-terminal", &["--"]),
                ("konsole", &["-e"]),
                ("xfce4-terminal", &["-x"]),
                ("kgx", &["--"]),
                ("xterm", &["-e"]),
            ];
            let mut last = std::io::Error::new(std::io::ErrorKind::NotFound, "Kein Terminalprogramm gefunden");
            for (term, pre) in attempts {
                let r = Command::new(term).args(pre).args(["bash", "-c", script, interp]).arg(p).current_dir(dir).spawn();
                match r {
                    Ok(_) => return Ok(()),
                    Err(e) => last = e,
                }
            }
            Err(last)
        }
    }

    /// Nach vorne holen übernimmt egui (instance::deliver)
    pub fn bring_to_front() {}
    pub fn allow_foreground(_: u32) {}

    /// macOS: Standardprogramm wählt man im Finder („Informationen“ → „Öffnen mit“) – kein Hinweis nötig
    #[cfg(target_os = "macos")]
    pub fn is_default() -> bool {
        true
    }
    #[cfg(target_os = "macos")]
    pub fn open_default_settings() {}

    /// Linux: Ist SpeedyPad Standardprogramm für Textdateien (`xdg-mime`)?
    #[cfg(not(target_os = "macos"))]
    pub fn is_default() -> bool {
        Command::new("xdg-mime")
            .args(["query", "default", "text/plain"])
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim() == super::DESKTOP_ID)
            .unwrap_or(false)
    }

    /// Linux: SpeedyPad als Standard für Textdateien eintragen. Läuft es als AppImage, wird zuerst ein
    /// Menüeintrag (.desktop-Datei und Symbol) im Benutzerprofil angelegt, der auf das AppImage zeigt.
    #[cfg(not(target_os = "macos"))]
    pub fn open_default_settings() {
        if let Some(appimage) = std::env::var_os("APPIMAGE") {
            if let Err(e) = install_appimage_entry(Path::new(&appimage)) {
                eprintln!("Menüeintrag: {e}");
            }
        }
        let mut args = vec!["default", super::DESKTOP_ID];
        args.extend(super::MIME_TYPES);
        let _ = Command::new("xdg-mime").args(args).status();
    }

    #[cfg(not(target_os = "macos"))]
    fn install_appimage_entry(appimage: &Path) -> std::io::Result<()> {
        use std::path::PathBuf;
        let data = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
            .ok_or_else(|| std::io::Error::other("HOME fehlt"))?;
        let apps = data.join("applications");
        let icons = data.join("icons/hicolor/256x256/apps");
        std::fs::create_dir_all(&apps)?;
        std::fs::create_dir_all(&icons)?;
        std::fs::write(icons.join("ch.sabineundmarc.speedypad.png"), include_bytes!("../assets/speedypad-256.png"))?;
        let exec = appimage.display().to_string().replace('\\', "\\\\").replace('"', "\\\"").replace('%', "%%");
        let entry = include_str!("../linux/ch.sabineundmarc.speedypad.desktop").replace("Exec=speedypad %F", &format!("Exec=\"{exec}\" %F"));
        std::fs::write(apps.join(super::DESKTOP_ID), entry)?;
        let _ = Command::new("update-desktop-database").arg(&apps).status();
        Ok(())
    }
}
#[cfg(not(windows))]
pub use imp_other::*;

/// Linux: Name der .desktop-Datei (muss zur App-ID des Fensters passen)
#[cfg(all(unix, not(target_os = "macos")))]
pub const DESKTOP_ID: &str = "ch.sabineundmarc.speedypad.desktop";

/// Linux: Dateitypen, für die „Als Standard festlegen“ SpeedyPad einträgt
#[cfg(all(unix, not(target_os = "macos")))]
pub const MIME_TYPES: [&str; 8] = ["text/plain", "text/x-log", "text/csv", "application/xml", "text/xml", "application/json", "text/markdown", "application/x-shellscript"];

/// Pfad für eine file://-Adresse (Sonderzeichen prozentkodiert)
#[cfg(all(unix, not(target_os = "macos")))]
fn uri_path(p: &std::path::Path) -> String {
    let mut out = String::new();
    for b in p.to_string_lossy().bytes() {
        if b.is_ascii_alphanumeric() || b"/-_.~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// Welche Dateien sich mit „Ausführen“ starten lassen
pub fn runnable_ext(ext: &str) -> bool {
    if cfg!(windows) {
        matches!(ext, "bat" | "cmd" | "ps1")
    } else {
        matches!(ext, "sh" | "bash" | "zsh" | "command" | "py")
    }
}

#[cfg(all(test, windows))]
mod tests {
    /// Startet echte Konsolenfenster – nur von Hand: cargo test --release -- --ignored
    #[test]
    #[ignore]
    fn run_script_with_spaces() {
        let dir = std::env::temp_dir().join("SpeedyPad Test Ordner (1)");
        std::fs::create_dir_all(&dir).unwrap();
        for (name, body) in [
            ("mein skript.bat", "@echo off\r\necho ok> \"%~dp0bat.out\"\r\nexit\r\n"),
            ("mein skript.ps1", "Set-Content -Path (Join-Path $PSScriptRoot 'ps1.out') -Value ok; Stop-Process -Id $PID\r\n"),
        ] {
            let p = dir.join(name);
            std::fs::write(&p, body).unwrap();
            super::run_script(&p).unwrap();
        }
        std::thread::sleep(std::time::Duration::from_secs(4));
        assert!(dir.join("bat.out").exists(), "bat nicht ausgeführt");
        assert!(dir.join("ps1.out").exists(), "ps1 nicht ausgeführt");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
