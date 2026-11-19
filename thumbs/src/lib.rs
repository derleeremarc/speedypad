//! Vorschaubilder für Textdateien im Windows-Explorer („Große Symbole“).
//!
//! Explorer lädt diese DLL als „Thumbnail Provider“ (IThumbnailProvider) in einem
//! eigenen Hilfsprozess. Sie liest den Anfang der Datei aus dem übergebenen Datenstrom
//! und zeichnet die ersten Zeilen mit Syntaxfarben auf ein Blatt.
//! Registrierung: siehe installer/SpeedyPad.iss.

#![allow(non_snake_case)]

#[path = "../../src/syntax.rs"]
pub mod syntax;
#[path = "../../src/textfile.rs"]
pub mod textfile;
pub mod render;
pub mod menu;

use std::ffi::c_void;
use std::sync::Mutex;
use windows::Win32::Foundation::{CLASS_E_CLASSNOTAVAILABLE, CLASS_E_NOAGGREGATION, E_FAIL, E_POINTER, S_FALSE};
use windows::Win32::Graphics::Gdi::{CreateDIBSection, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, HBITMAP};
use windows::Win32::System::Com::{CoTaskMemFree, STATSTG, IClassFactory, IClassFactory_Impl, IStream, STATFLAG_DEFAULT};
use windows::Win32::UI::Shell::PropertiesSystem::{IInitializeWithStream, IInitializeWithStream_Impl};
use windows::Win32::UI::Shell::{IThumbnailProvider, IThumbnailProvider_Impl, WTSAT_RGB, WTS_ALPHATYPE};
use windows_core::{implement, IUnknown, Interface, Ref, BOOL, GUID, HRESULT};

/// CLSID des Vorschau-Anbieters (muss mit dem Installer übereinstimmen).
pub const CLSID_SPEEDYPAD_THUMBS: GUID = GUID::from_u128(0x8d2c4f61_3a7b_4e19_b5c2_6f0e9a1d7b34);

/// Für die Vorschau genügt der Anfang der Datei.
const READ_BYTES: usize = 64 * 1024;

fn create_bitmap(bgra: &[u8], w: i32, h: i32) -> Option<HBITMAP> {
    let bmi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w,
            biHeight: -h,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut bits: *mut c_void = std::ptr::null_mut();
    let hbmp = unsafe { CreateDIBSection(None, &bmi, DIB_RGB_COLORS, &mut bits, None, 0) }.ok()?;
    if bits.is_null() {
        return None;
    }
    unsafe { std::ptr::copy_nonoverlapping(bgra.as_ptr(), bits as *mut u8, bgra.len()) };
    Some(hbmp)
}

#[implement(IInitializeWithStream, IThumbnailProvider)]
struct ThumbnailProvider {
    /// (Anfang der Datei, Dateiendung)
    data: Mutex<(Vec<u8>, String)>,
}

impl IInitializeWithStream_Impl for ThumbnailProvider_Impl {
    fn Initialize(&self, pstream: Ref<IStream>, _grfmode: u32) -> windows_core::Result<()> {
        let stream = pstream.ok()?;
        let mut data = self.data.lock().map_err(|_| windows_core::Error::from(E_FAIL))?;
        data.0.clear();
        // Dateiname aus dem Datenstrom (für die Sprache)
        let mut st = STATSTG::default();
        if unsafe { stream.Stat(&mut st, STATFLAG_DEFAULT) }.is_ok() && !st.pwcsName.is_null() {
            let name = unsafe { st.pwcsName.to_string() }.unwrap_or_default();
            unsafe { CoTaskMemFree(Some(st.pwcsName.0 as *const c_void)) };
            data.1 = name.rsplit_once('.').map(|(_, e)| e.to_string()).unwrap_or_default();
        }
        let mut buf = vec![0u8; READ_BYTES];
        while data.0.len() < READ_BYTES {
            let mut read = 0u32;
            let want = (READ_BYTES - data.0.len()) as u32;
            let hr = unsafe { stream.Read(buf.as_mut_ptr() as *mut c_void, want, Some(&mut read)) };
            if hr.is_err() || read == 0 {
                break;
            }
            data.0.extend_from_slice(&buf[..read as usize]);
        }
        Ok(())
    }
}

impl IThumbnailProvider_Impl for ThumbnailProvider_Impl {
    fn GetThumbnail(&self, cx: u32, phbmp: *mut HBITMAP, pdwalpha: *mut WTS_ALPHATYPE) -> windows_core::Result<()> {
        if phbmp.is_null() || pdwalpha.is_null() {
            return Err(E_POINTER.into());
        }
        let data = self.data.lock().map_err(|_| windows_core::Error::from(E_FAIL))?;
        // Ein Fehler darf Explorer nicht mitreißen
        let result = std::panic::catch_unwind(|| render::render(&data.0, &data.1, cx));
        let (bgra, w, h) = match result {
            Ok(Some(r)) => r,
            _ => return Err(E_FAIL.into()),
        };
        let hbmp = create_bitmap(&bgra, w, h).ok_or_else(|| windows_core::Error::from(E_FAIL))?;
        unsafe {
            *phbmp = hbmp;
            *pdwalpha = WTSAT_RGB;
        }
        Ok(())
    }
}

#[implement(IClassFactory)]
struct ClassFactory {
    menu: bool,
}

impl IClassFactory_Impl for ClassFactory_Impl {
    fn CreateInstance(&self, punkouter: Ref<IUnknown>, riid: *const GUID, ppvobject: *mut *mut c_void) -> windows_core::Result<()> {
        if !punkouter.is_null() {
            return Err(CLASS_E_NOAGGREGATION.into());
        }
        let obj: IUnknown = if self.menu {
            menu::create().cast()?
        } else {
            ThumbnailProvider { data: Mutex::new((Vec::new(), String::new())) }.into()
        };
        unsafe { obj.query(riid, ppvobject).ok() }
    }

    fn LockServer(&self, _flock: BOOL) -> windows_core::Result<()> {
        Ok(())
    }
}

#[no_mangle]
unsafe extern "system" fn DllGetClassObject(rclsid: *const GUID, riid: *const GUID, ppv: *mut *mut c_void) -> HRESULT {
    if rclsid.is_null() || riid.is_null() || ppv.is_null() {
        return E_POINTER;
    }
    *ppv = std::ptr::null_mut();
    let menu = match *rclsid {
        CLSID_SPEEDYPAD_THUMBS => false,
        menu::CLSID_SPEEDYPAD_MENU => true,
        _ => return CLASS_E_CLASSNOTAVAILABLE,
    };
    let factory: IClassFactory = ClassFactory { menu }.into();
    factory.query(riid, ppv)
}

#[no_mangle]
extern "system" fn DllCanUnloadNow() -> HRESULT {
    S_FALSE
}
