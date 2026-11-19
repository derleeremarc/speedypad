//! „Edit with SpeedyPad“ im neuen Kontextmenü von Windows 11 (IExplorerCommand).
//!
//! Das neue Menü zeigt nur Einträge von Apps mit Paket-Identität. Der Installer registriert
//! dafür ein „Sparse Package“ (installer/sparse/AppxManifest.xml), das auf diese Klasse
//! verweist; Explorer lädt die DLL dann in einem Hilfsprozess (dllhost).

use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use windows::Win32::Foundation::{E_NOTIMPL, HMODULE, MAX_PATH};
use windows::Win32::System::Com::{CoTaskMemFree, IBindCtx};
use windows::Win32::System::LibraryLoader::{
    GetModuleFileNameW, GetModuleHandleExW, GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
};
use windows::Win32::UI::Shell::{
    IEnumExplorerCommand, IExplorerCommand, IExplorerCommand_Impl, IShellItemArray, SHStrDupW, ECF_DEFAULT, ECS_ENABLED, ECS_HIDDEN,
    SIGDN_FILESYSPATH,
};
use windows_core::{implement, Ref, BOOL, GUID, HSTRING, PCWSTR, PWSTR};

/// CLSID des Menübefehls (muss mit installer/sparse/AppxManifest.xml übereinstimmen).
pub const CLSID_SPEEDYPAD_MENU: GUID = GUID::from_u128(0x5b0e7a93_c41d_4f2a_9e68_3d7f1b2c8a45);

/// Ordner dieser DLL (dort liegt auch SpeedyPad.exe).
fn install_dir() -> Option<PathBuf> {
    let mut module = HMODULE::default();
    unsafe {
        GetModuleHandleExW(
            GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
            PCWSTR(install_dir as *const u16),
            &mut module,
        )
        .ok()?;
    }
    let mut buf = vec![0u16; MAX_PATH as usize * 4];
    let n = unsafe { GetModuleFileNameW(Some(module), &mut buf) } as usize;
    if n == 0 || n >= buf.len() {
        return None;
    }
    PathBuf::from(String::from_utf16_lossy(&buf[..n])).parent().map(|p| p.to_path_buf())
}

fn exe() -> Option<PathBuf> {
    install_dir().map(|d| d.join("SpeedyPad.exe")).filter(|p| p.is_file())
}

fn dup(s: &str) -> windows_core::Result<PWSTR> {
    unsafe { SHStrDupW(&HSTRING::from(s)) }
}

/// Dateisystempfade der ausgewählten Einträge (None, wenn einer keiner ist).
fn paths(items: &IShellItemArray) -> Option<Vec<PathBuf>> {
    let count = unsafe { items.GetCount() }.ok()?;
    let mut out = Vec::with_capacity(count as usize);
    for i in 0..count {
        let item = unsafe { items.GetItemAt(i) }.ok()?;
        let name = unsafe { item.GetDisplayName(SIGDN_FILESYSPATH) }.ok()?;
        let s = unsafe { name.to_string() }.unwrap_or_default();
        unsafe { CoTaskMemFree(Some(name.0 as *const _)) };
        if s.is_empty() {
            return None;
        }
        out.push(PathBuf::from(s));
    }
    Some(out)
}

#[implement(IExplorerCommand)]
pub struct EditCommand;

impl IExplorerCommand_Impl for EditCommand_Impl {
    fn GetTitle(&self, _items: Ref<IShellItemArray>) -> windows_core::Result<PWSTR> {
        dup("Edit with SpeedyPad")
    }

    fn GetIcon(&self, _items: Ref<IShellItemArray>) -> windows_core::Result<PWSTR> {
        match exe() {
            Some(p) => dup(&format!("{},0", p.display())),
            None => Err(E_NOTIMPL.into()),
        }
    }

    fn GetToolTip(&self, _items: Ref<IShellItemArray>) -> windows_core::Result<PWSTR> {
        Err(E_NOTIMPL.into())
    }

    fn GetCanonicalName(&self) -> windows_core::Result<GUID> {
        Ok(CLSID_SPEEDYPAD_MENU)
    }

    fn GetState(&self, items: Ref<IShellItemArray>, _ok_to_be_slow: BOOL) -> windows_core::Result<u32> {
        // Nur für echte Dateien anbieten (nicht z. B. für Einträge in ZIP-Ordnern)
        let ok = items.ok().ok().and_then(paths).is_some_and(|p| !p.is_empty());
        Ok(if ok { ECS_ENABLED.0 as u32 } else { ECS_HIDDEN.0 as u32 })
    }

    fn Invoke(&self, items: Ref<IShellItemArray>, _bind: Ref<IBindCtx>) -> windows_core::Result<()> {
        let items = items.ok()?;
        let files = paths(items).unwrap_or_default();
        let exe = exe().ok_or_else(|| windows_core::Error::from(E_NOTIMPL))?;
        // Ein Start mit allen Dateien – die laufende Instanz übernimmt sie.
        let mut cmd = std::process::Command::new(exe);
        for f in &files {
            cmd.arg(f);
        }
        const CREATE_BREAKAWAY_FROM_JOB: u32 = 0x0100_0000;
        if cmd.creation_flags(CREATE_BREAKAWAY_FROM_JOB).spawn().is_err() {
            cmd.creation_flags(0).spawn().map_err(|_| windows_core::Error::from(E_NOTIMPL))?;
        }
        Ok(())
    }

    fn GetFlags(&self) -> windows_core::Result<u32> {
        Ok(ECF_DEFAULT.0 as u32)
    }

    fn EnumSubCommands(&self) -> windows_core::Result<IEnumExplorerCommand> {
        Err(E_NOTIMPL.into())
    }
}

pub fn create() -> IExplorerCommand {
    EditCommand.into()
}
