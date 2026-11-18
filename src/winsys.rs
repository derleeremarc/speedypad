//! Windows-Integration: Standardprogramm, Explorer, Drucken, Fenster nach vorne holen.

pub const PROG_ID: &str = "SpeedyPad.Text";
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
    pub fn shell_open(_: &str) {}
    pub fn open_default_settings() {}
    pub fn is_default() -> bool {
        false
    }
    pub fn show_in_folder(_: &std::path::Path) {}
    pub fn print_file(_: &std::path::Path) -> bool {
        false
    }
    pub fn bring_to_front() {}
    pub fn allow_foreground(_: u32) {}
}
#[cfg(not(windows))]
pub use imp_other::*;
