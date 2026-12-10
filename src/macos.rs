//! macOS-Integration:
//! - Dateien aus dem Finder öffnen (Doppelklick, „Öffnen mit“, aufs Dock-Symbol ziehen):
//!   macOS schickt dafür ein Apple Event statt Kommandozeilen-Argumenten.
//! - Systemsprache.

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObject};
use objc2::{define_class, msg_send, sel, AllocAnyThread};
use objc2_app_kit::NSApplicationWillFinishLaunchingNotification;
use objc2_foundation::{NSAppleEventDescriptor, NSAppleEventManager, NSLocale, NSNotification, NSNotificationCenter};
use std::ptr::NonNull;
use std::sync::atomic::{AtomicPtr, Ordering};

/// Vierzeichen-Code der Apple Events, z. B. `b"odoc"`.
const fn four(c: &[u8; 4]) -> u32 {
    u32::from_be_bytes(*c)
}

define_class!(
    #[unsafe(super(NSObject))]
    #[name = "SpeedyPadMacHandler"]
    struct Handler;

    impl Handler {
        /// Apple Event „Dokumente öffnen“ (kAEOpenDocuments).
        #[unsafe(method(openDocuments:withReply:))]
        fn open_documents(&self, event: &NSAppleEventDescriptor, _reply: &NSAppleEventDescriptor) {
            let Some(list) = event.paramDescriptorForKeyword(four(b"----")) else { return };
            let n = list.numberOfItems();
            let urls: Vec<_> = if n > 0 {
                (1..=n).filter_map(|i| list.descriptorAtIndex(i)).filter_map(|d| d.fileURLValue()).collect()
            } else {
                list.fileURLValue().into_iter().collect()
            };
            let paths: Vec<_> = urls.iter().filter_map(|u| u.path()).map(|p| std::path::PathBuf::from(p.to_string())).collect();
            crate::instance::deliver(paths);
        }
    }
);

static HANDLER: AtomicPtr<Handler> = AtomicPtr::new(std::ptr::null_mut());

fn handler() -> &'static Handler {
    let p = HANDLER.load(Ordering::Acquire);
    if !p.is_null() {
        return unsafe { &*p };
    }
    let h: Retained<Handler> = unsafe { msg_send![Handler::alloc(), init] };
    let raw = Retained::into_raw(h);
    match HANDLER.compare_exchange(std::ptr::null_mut(), raw, Ordering::AcqRel, Ordering::Acquire) {
        Ok(_) => unsafe { &*raw },
        Err(existing) => {
            drop(unsafe { Retained::from_raw(raw) });
            unsafe { &*existing }
        }
    }
}

/// Vor dem Start von eframe aufrufen. Den Apple-Event-Handler setzen wir erst, wenn
/// NSApplication den Start abschliesst – sonst überschreibt AppKit ihn mit seinem eigenen.
pub fn install() {
    let block = RcBlock::new(|_: NonNull<NSNotification>| {
        let obj: &AnyObject = handler();
        unsafe {
            NSAppleEventManager::sharedAppleEventManager().setEventHandler_andSelector_forEventClass_andEventID(
                obj,
                sel!(openDocuments:withReply:),
                four(b"aevt"),
                four(b"odoc"),
            );
        }
    });
    let center = NSNotificationCenter::defaultCenter();
    let token = unsafe { center.addObserverForName_object_queue_usingBlock(Some(NSApplicationWillFinishLaunchingNotification), None, None, &block) };
    std::mem::forget(token);
}

/// Ist Deutsch die bevorzugte Sprache (Systemeinstellungen → Sprache & Region)?
pub fn prefers_german() -> bool {
    NSLocale::preferredLanguages().firstObject().map(|l| l.to_string().starts_with("de")).unwrap_or(false)
}
