//! Editor: Tabs, Dateien, Sitzung, Suchen/Ersetzen.

mod ui;

use crate::i18n::{self, t, Lang};
use crate::settings::{self, Session, SessionTab, Settings};
use crate::syntax;
use crate::textfile::{self, Encoding, Eol};
use crate::{instance, winsys};
use egui::text::{CCursor, CCursorRange};
use egui::text_edit::TextEditState;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::SystemTime;

/// Größte Datei, die geöffnet wird.
const MAX_FILE: u64 = 64 * 1024 * 1024;
/// Darüber keine Syntax-Hervorhebung (Tippen bliebe sonst nicht flüssig).
pub const MAX_HIGHLIGHT: usize = 2 * 1024 * 1024;

fn hash_text(s: &str) -> u64 {
    let mut h = std::hash::DefaultHasher::new();
    s.hash(&mut h);
    h.finish()
}

fn char_to_byte(s: &str, ci: usize) -> usize {
    s.char_indices().nth(ci).map(|(b, _)| b).unwrap_or(s.len())
}

fn byte_to_char(s: &str, bi: usize) -> usize {
    s[..bi.min(s.len())].chars().count()
}

fn disk_stamp(p: &Path) -> Option<(SystemTime, u64)> {
    let m = std::fs::metadata(p).ok()?;
    Some((m.modified().ok()?, m.len()))
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Conflict {
    Changed,
    Deleted,
}

/// Fertig gesetzter Text (Galley) – wird nur neu berechnet, wenn sich etwas ändert.
pub struct LayoutCache {
    text: String,
    lang: syntax::Lang,
    size: f32,
    wrap: f32,
    galley: Arc<egui::Galley>,
}

pub struct Tab {
    pub id: u64,
    pub path: Option<PathBuf>,
    pub title: String,
    pub text: String,
    saved_hash: u64,
    pub dirty: bool,
    pub enc: Encoding,
    pub eol: Eol,
    pub syntax: syntax::Lang,
    syntax_manual: bool,
    disk: Option<(SystemTime, u64)>,
    pub conflict: Option<Conflict>,
    backup_stale: bool,
    /// Auswahl (primär, sekundär) in Zeichen
    pub cursor: (usize, usize),
    pending_sel: Option<(usize, usize)>,
    scroll_to_cursor: bool,
    focus: bool,
    rev: u64,
    lines: (u64, usize),
    caret: ((u64, usize), (usize, usize)),
    pub layout: Option<LayoutCache>,
    /// Treffer der Suche (Zeichen), wird hervorgehoben
    pub hit: Option<(usize, usize)>,
}

impl Tab {
    fn new(id: u64, title: String) -> Tab {
        Tab {
            id,
            path: None,
            title,
            text: String::new(),
            saved_hash: hash_text(""),
            dirty: false,
            enc: Encoding::Utf8,
            eol: Eol::CrLf,
            syntax: syntax::Lang::Text,
            syntax_manual: false,
            disk: None,
            conflict: None,
            backup_stale: false,
            cursor: (0, 0),
            pending_sel: None,
            scroll_to_cursor: false,
            focus: true,
            rev: 1,
            lines: (0, 1),
            caret: ((0, usize::MAX), (1, 1)),
            layout: None,
            hit: None,
        }
    }

    pub fn name(&self) -> String {
        match &self.path {
            Some(p) => p.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| p.display().to_string()),
            None => self.title.clone(),
        }
    }

    pub fn editor_id(&self) -> egui::Id {
        egui::Id::unique(("speedypad-editor", self.id))
    }

    fn is_blank(&self) -> bool {
        self.path.is_none() && self.text.is_empty() && !self.dirty
    }

    /// Nach jeder Textänderung aufrufen.
    pub fn changed(&mut self) {
        self.rev += 1;
        self.dirty = hash_text(&self.text) != self.saved_hash;
        self.backup_stale = true;
        self.hit = None;
    }

    fn mark_saved(&mut self) {
        self.saved_hash = hash_text(&self.text);
        self.dirty = false;
        self.backup_stale = true;
        self.disk = self.path.as_deref().and_then(disk_stamp);
        self.conflict = None;
    }

    pub fn line_count(&mut self) -> usize {
        if self.lines.0 != self.rev {
            self.lines = (self.rev, self.text.bytes().filter(|&b| b == b'\n').count() + 1);
        }
        self.lines.1
    }

    /// Zeile und Spalte (ab 1) des Cursors.
    pub fn line_col(&mut self) -> (usize, usize) {
        let key = (self.rev, self.cursor.0);
        if self.caret.0 != key {
            let b = char_to_byte(&self.text, self.cursor.0);
            let before = &self.text[..b];
            let line = before.bytes().filter(|&c| c == b'\n').count() + 1;
            let ls = before.rfind('\n').map(|p| p + 1).unwrap_or(0);
            let col = before[ls..].chars().count() + 1;
            self.caret = (key, (line, col));
        }
        self.caret.1
    }

    pub fn select(&mut self, a: usize, b: usize) {
        self.pending_sel = Some((a, b));
        self.scroll_to_cursor = true;
        self.focus = true;
    }

    fn set_syntax_from_path(&mut self) {
        if self.syntax_manual {
            return;
        }
        let by_path = self.path.as_deref().map(syntax::Lang::from_path).unwrap_or(syntax::Lang::Text);
        self.syntax = if by_path == syntax::Lang::Text { syntax::Lang::sniff(&self.text) } else { by_path };
    }
}

#[derive(Default)]
pub struct Find {
    pub open: bool,
    pub replace: bool,
    pub query: String,
    pub replacement: String,
    pub focus: bool,
    pub message: String,
    /// (Suchbegriff+Optionen+Revision) -> Anzahl Treffer
    count: Option<(u64, Result<usize, String>)>,
}

/// Was nach der Frage „Änderungen speichern?“ passieren soll
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ask {
    CloseTab(u64),
    Reload(u64),
}

pub struct App {
    pub s: Settings,
    s_saved: Settings,
    pub tabs: Vec<Tab>,
    pub active: usize,
    next_id: u64,
    pub find: Find,
    pub goto: Option<String>,
    pub error: Option<String>,
    pub status: String,
    status_until: f64,
    pub about: bool,
    pub ask: Option<Ask>,
    /// ANSI kann Zeichen nicht speichern: (Tab-ID, fehlende Zeichen)
    pub ansi_problem: Option<(u64, String)>,
    pub logo: Option<egui::TextureHandle>,
    title: String,
    last_persist: f64,
    session_dirty: bool,
    last_disk_check: f64,
    pub is_default: bool,
    closed: Vec<PathBuf>,
    pub tab_rects: Vec<egui::Rect>,
    pub drag_tab: Option<usize>,
    ppp_fixed: bool,
    /// Website-Screenshots: Sitzung nicht anfassen
    demo: bool,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, files: Vec<PathBuf>) -> App {
        ui::setup_fonts(&cc.egui_ctx);
        ui::setup_style(&cc.egui_ctx);
        instance::set_context(&cc.egui_ctx);
        let s = settings::load();
        let logo = image::load_from_memory(include_bytes!("../assets/speedypad-256.png")).ok().map(|i| {
            let i = i.to_rgba8();
            let ci = egui::ColorImage::from_rgba_unmultiplied([i.width() as usize, i.height() as usize], i.as_raw());
            cc.egui_ctx.load_texture("logo", ci, egui::TextureOptions::LINEAR)
        });
        let mut app = App {
            s_saved: s.clone(),
            s,
            tabs: vec![],
            active: 0,
            next_id: 1,
            find: Find::default(),
            goto: None,
            error: None,
            status: String::new(),
            status_until: 0.0,
            about: false,
            ask: None,
            ansi_problem: None,
            logo,
            title: String::new(),
            last_persist: 0.0,
            session_dirty: false,
            last_disk_check: 0.0,
            is_default: winsys::is_default(),
            closed: vec![],
            tab_rects: vec![],
            drag_tab: None,
            ppp_fixed: false,
            demo: std::env::var_os("SPEEDYPAD_DEMO").is_some(),
        };
        if let Ok(demo) = std::env::var("SPEEDYPAD_DEMO") {
            app.demo(&demo, &cc.egui_ctx);
        } else {
            app.restore_session();
        }
        for f in &files {
            app.open_path(f);
        }
        if app.tabs.is_empty() {
            app.new_tab();
        }
        app
    }

    // -----------------------------------------------------------------------
    // Sitzung

    fn restore_session(&mut self) {
        let sess = settings::load_session();
        let mut keep_backups = vec![];
        for st in &sess.tabs {
            self.next_id = self.next_id.max(st.id + 1);
            let backup = if st.backup { std::fs::read_to_string(settings::backup_path(st.id)).ok() } else { None };
            let mut tab = Tab::new(st.id, st.title.clone());
            tab.path = st.path.clone();
            tab.enc = st.encoding;
            tab.eol = st.eol;
            let mut on_disk = None;
            if let Some(p) = &st.path {
                if let Ok(bytes) = std::fs::read(p) {
                    let (text, enc, eol) = textfile::decode(&bytes);
                    on_disk = Some((text, enc, eol));
                    tab.disk = disk_stamp(p);
                }
            }
            match (backup, on_disk) {
                (Some(b), Some((disk, _, _))) => {
                    tab.saved_hash = hash_text(&disk);
                    tab.text = b;
                }
                (Some(b), None) => {
                    // Datei fehlt (oder unbenannt): Inhalt aus der Sicherung, als geändert
                    tab.saved_hash = if st.path.is_some() { 0 } else { hash_text("") };
                    tab.text = b;
                    if st.path.is_some() {
                        tab.conflict = Some(Conflict::Deleted);
                    }
                }
                (None, Some((disk, enc, eol))) => {
                    tab.saved_hash = hash_text(&disk);
                    tab.text = disk;
                    tab.enc = enc;
                    tab.eol = eol;
                }
                (None, None) => {
                    if st.path.is_some() {
                        continue; // Datei gibt es nicht mehr und nichts Ungespeichertes
                    }
                }
            }
            if let Some(l) = st.syntax {
                tab.syntax = l;
                tab.syntax_manual = true;
            }
            tab.set_syntax_from_path();
            tab.changed();
            tab.backup_stale = false;
            let c = st.cursor.min(tab.text.chars().count());
            tab.cursor = (c, c);
            tab.pending_sel = Some((c, c));
            tab.scroll_to_cursor = true;
            if tab.path.is_none() && tab.text.is_empty() {
                continue; // leere unbenannte Tabs nicht wiederherstellen
            }
            if st.backup {
                keep_backups.push(settings::backup_path(st.id));
            }
            self.tabs.push(tab);
        }
        self.active = sess.active.min(self.tabs.len().saturating_sub(1));
        // verwaiste Sicherungen aufräumen
        if let Ok(rd) = std::fs::read_dir(settings::backup_dir()) {
            for e in rd.flatten() {
                if !keep_backups.contains(&e.path()) {
                    let _ = std::fs::remove_file(e.path());
                }
            }
        }
    }

    /// Sitzung und Sicherungen schreiben. `force`: sofort (beim Beenden).
    fn persist(&mut self, now: f64, force: bool) {
        if self.demo {
            return;
        }
        let stale = self.tabs.iter().any(|t| t.backup_stale);
        if !force && (!stale && !self.session_dirty || now - self.last_persist < 1.5) {
            return;
        }
        self.last_persist = now;
        self.session_dirty = false;
        let mut sess = Session { tabs: vec![], active: self.active };
        for t in &mut self.tabs {
            let backup = t.dirty;
            if t.backup_stale || force {
                let bp = settings::backup_path(t.id);
                if backup {
                    let _ = settings::write_atomic(&bp, t.text.as_bytes());
                } else {
                    let _ = std::fs::remove_file(&bp);
                }
                t.backup_stale = false;
            }
            sess.tabs.push(SessionTab {
                id: t.id,
                path: t.path.clone(),
                title: t.title.clone(),
                backup,
                encoding: t.enc,
                eol: t.eol,
                syntax: t.syntax_manual.then_some(t.syntax),
                cursor: t.cursor.0,
            });
        }
        settings::save_session(&sess);
    }

    // -----------------------------------------------------------------------
    // Tabs

    pub fn tab(&mut self) -> &mut Tab {
        &mut self.tabs[self.active]
    }

    fn untitled_name(&self) -> String {
        let base = t("Neu", "new");
        let mut n = 1;
        while self.tabs.iter().any(|t| t.path.is_none() && t.title == format!("{base} {n}")) {
            n += 1;
        }
        format!("{base} {n}")
    }

    pub fn new_tab(&mut self) {
        let tab = Tab::new(self.next_id, self.untitled_name());
        self.next_id += 1;
        self.tabs.push(tab);
        self.active = self.tabs.len() - 1;
        self.session_dirty = true;
    }

    pub fn switch_tab(&mut self, i: usize) {
        if i < self.tabs.len() && i != self.active {
            self.active = i;
            self.tabs[i].focus = true;
            self.session_dirty = true;
        }
    }

    /// Tab schließen – bei ungespeicherten Änderungen erst fragen.
    pub fn close_tab(&mut self, i: usize) {
        if i >= self.tabs.len() {
            return;
        }
        if self.tabs[i].dirty {
            self.switch_tab(i);
            self.ask = Some(Ask::CloseTab(self.tabs[i].id));
            return;
        }
        self.remove_tab(i);
    }

    pub fn remove_tab(&mut self, i: usize) {
        let tab = self.tabs.remove(i);
        let _ = std::fs::remove_file(settings::backup_path(tab.id));
        if let Some(p) = tab.path {
            self.closed.push(p);
        }
        if self.tabs.is_empty() {
            self.new_tab();
        }
        if self.active > i || self.active >= self.tabs.len() {
            self.active = self.active.saturating_sub(1).min(self.tabs.len() - 1);
        }
        self.tabs[self.active].focus = true;
        self.session_dirty = true;
    }

    pub fn close_others(&mut self, keep: usize, only_right: bool) {
        let id = self.tabs[keep].id;
        let mut i = self.tabs.len();
        while i > 0 {
            i -= 1;
            if self.tabs[i].id == id || (only_right && i < keep) || self.ask.is_some() {
                continue;
            }
            self.close_tab(i);
        }
        if let Some(p) = self.tabs.iter().position(|t| t.id == id) {
            if self.ask.is_none() {
                self.active = p;
            }
        }
    }

    pub fn reopen_closed(&mut self) {
        if let Some(p) = self.closed.pop() {
            self.open_path(&p);
        }
    }

    pub fn index_of(&self, id: u64) -> Option<usize> {
        self.tabs.iter().position(|t| t.id == id)
    }

    pub fn move_tab(&mut self, from: usize, to: usize) {
        if from == to || from >= self.tabs.len() || to >= self.tabs.len() {
            return;
        }
        let tab = self.tabs.remove(from);
        self.tabs.insert(to, tab);
        if self.active == from {
            self.active = to;
        } else if from < self.active && to >= self.active {
            self.active -= 1;
        } else if from > self.active && to <= self.active {
            self.active += 1;
        }
        self.session_dirty = true;
    }

    // -----------------------------------------------------------------------
    // Dateien

    pub fn set_status(&mut self, s: impl Into<String>, ctx: &egui::Context) {
        self.status = s.into();
        self.status_until = ctx.input(|i| i.time) + 5.0;
    }

    pub fn dialog_open(&mut self) {
        let mut dlg = rfd::FileDialog::new()
            .add_filter(t("Alle Dateien", "All files"), &["*"])
            .add_filter(t("Textdateien", "Text files"), &["txt", "log", "md", "csv", "tsv"])
            .add_filter("XML / HTML", &["xml", "config", "xaml", "svg", "html", "htm", "csproj"])
            .add_filter(t("Skripte", "Scripts"), &["bat", "cmd", "ps1", "sh", "py", "sql", "js"])
            .add_filter(t("Konfiguration", "Configuration"), &["ini", "cfg", "inf", "reg", "json", "yml", "yaml", "toml"]);
        if let Some(d) = self.tabs.get(self.active).and_then(|t| t.path.as_ref()).and_then(|p| p.parent()) {
            dlg = dlg.set_directory(d);
        }
        for p in dlg.pick_files().unwrap_or_default() {
            self.open_path(&p);
        }
    }

    pub fn open_path(&mut self, p: &Path) {
        if p.as_os_str().is_empty() {
            return;
        }
        let p = std::path::absolute(p).unwrap_or_else(|_| p.to_path_buf());
        if let Some(i) = self.tabs.iter().position(|t| t.path.as_deref().is_some_and(|x| same_file(x, &p))) {
            self.switch_tab(i);
            return;
        }
        if p.is_dir() {
            self.error = Some(format!("{}\n{}", p.display(), t("ist ein Ordner.", "is a folder.")));
            return;
        }
        let size = std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
        if size > MAX_FILE {
            self.error = Some(format!(
                "{}\n\n{} ({} MB)",
                p.display(),
                t("Die Datei ist zu groß für SpeedyPad.", "The file is too large for SpeedyPad."),
                size / 1024 / 1024
            ));
            return;
        }
        let bytes = match std::fs::read(&p) {
            Ok(b) => b,
            Err(e) => {
                self.error = Some(format!("{}\n{}\n\n{e}", p.display(), t("konnte nicht geöffnet werden.", "could not be opened.")));
                return;
            }
        };
        let (text, enc, eol) = textfile::decode(&bytes);
        let mut tab = Tab::new(self.next_id, String::new());
        self.next_id += 1;
        tab.path = Some(p.clone());
        tab.saved_hash = hash_text(&text);
        tab.text = text;
        tab.enc = enc;
        tab.eol = eol;
        tab.disk = disk_stamp(&p);
        tab.set_syntax_from_path();
        tab.changed();
        tab.pending_sel = Some((0, 0));
        // Ein leerer, unbenannter Tab wird ersetzt
        if self.tabs.get(self.active).is_some_and(|t| t.is_blank()) {
            self.tabs[self.active] = tab;
        } else {
            self.tabs.push(tab);
            self.active = self.tabs.len() - 1;
        }
        self.s.add_recent(&p);
        self.session_dirty = true;
    }

    /// Speichern. `as_new`: immer nach Namen fragen. Gibt `true` zurück, wenn gespeichert.
    pub fn save(&mut self, i: usize, as_new: bool) -> bool {
        let Some(tab) = self.tabs.get(i) else { return false };
        let path = match (&tab.path, as_new) {
            (Some(p), false) => p.clone(),
            _ => {
                let name = match &tab.path {
                    Some(p) => p.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default(),
                    None => format!("{}.txt", tab.title),
                };
                let mut dlg = rfd::FileDialog::new()
                    .add_filter(t("Alle Dateien", "All files"), &["*"])
                    .add_filter(t("Textdatei", "Text file"), &["txt"])
                    .set_file_name(name);
                if let Some(d) = tab.path.as_ref().and_then(|p| p.parent()).or_else(|| self.s.recent.first().and_then(|p| p.parent())) {
                    dlg = dlg.set_directory(d);
                }
                match dlg.save_file() {
                    Some(p) => p,
                    None => return false,
                }
            }
        };
        let bytes = match textfile::encode(&tab.text, tab.enc, tab.eol) {
            Ok(b) => b,
            Err(missing) => {
                self.ansi_problem = Some((tab.id, missing));
                return false;
            }
        };
        if let Err(e) = std::fs::write(&path, &bytes) {
            self.error = Some(format!(
                "{}\n{}\n\n{e}",
                t("Die Datei konnte nicht gespeichert werden:", "The file could not be saved:"),
                path.display()
            ));
            return false;
        }
        let tab = &mut self.tabs[i];
        let renamed = tab.path.as_ref() != Some(&path);
        tab.path = Some(path.clone());
        tab.mark_saved();
        if renamed {
            tab.set_syntax_from_path();
            tab.layout = None;
        }
        self.s.add_recent(&path);
        self.session_dirty = true;
        true
    }

    pub fn save_all(&mut self) {
        for i in 0..self.tabs.len() {
            if self.tabs[i].dirty && !self.save(i, false) {
                self.switch_tab(i);
                return;
            }
        }
    }

    /// Datei neu von der Festplatte laden (optional mit anderer Kodierung).
    pub fn reload(&mut self, i: usize, enc: Option<Encoding>) {
        let Some(p) = self.tabs[i].path.clone() else { return };
        match std::fs::read(&p) {
            Ok(bytes) => {
                let (text, enc, eol) = match enc {
                    Some(e) => {
                        let raw = textfile::decode_with(&bytes, e);
                        (textfile::normalize(&raw), e, textfile::detect_eol(&raw))
                    }
                    None => textfile::decode(&bytes),
                };
                let tab = &mut self.tabs[i];
                let cur = tab.cursor.0.min(text.chars().count());
                tab.text = text;
                tab.enc = enc;
                tab.eol = eol;
                tab.mark_saved();
                tab.changed();
                tab.pending_sel = Some((cur, cur));
            }
            Err(e) => self.error = Some(format!("{}\n\n{e}", p.display())),
        }
    }

    /// Prüft, ob offene Dateien außerhalb von SpeedyPad geändert wurden.
    fn check_disk(&mut self, ctx: &egui::Context) {
        let mut reloaded = vec![];
        for i in 0..self.tabs.len() {
            let tab = &mut self.tabs[i];
            let Some(p) = tab.path.clone() else { continue };
            if tab.conflict.is_some() {
                continue;
            }
            let now = disk_stamp(&p);
            if now == tab.disk {
                continue;
            }
            match now {
                None => {
                    if tab.disk.is_some() {
                        tab.conflict = Some(Conflict::Deleted);
                        tab.disk = None;
                    }
                }
                Some(_) if !tab.dirty => {
                    reloaded.push(i);
                }
                Some(_) => tab.conflict = Some(Conflict::Changed),
            }
        }
        for i in reloaded {
            let name = self.tabs[i].name();
            self.reload(i, None);
            self.set_status(format!("{name}: {}", t("außerhalb geändert – neu geladen", "changed outside – reloaded")), ctx);
        }
    }

    // -----------------------------------------------------------------------
    // Bearbeiten

    pub fn set_text(&mut self, text: String, sel: (usize, usize)) {
        let tab = self.tab();
        tab.text = text;
        tab.changed();
        tab.select(sel.0, sel.1);
    }

    /// Rückgängig/Wiederholen über den Verlauf des Textfelds (für Knöpfe und Menü).
    pub fn undo_redo(&mut self, ctx: &egui::Context, redo: bool) {
        let tab = &mut self.tabs[self.active];
        let id = tab.editor_id();
        let Some(mut st) = TextEditState::load(ctx, id) else { return };
        let mut u = st.undoer();
        let cur = st.cursor.char_range().unwrap_or(CCursorRange::one(CCursor::new(0)));
        let current = (cur, tab.text.clone());
        let r = if redo { u.redo(&current).cloned() } else { u.undo(&current).cloned() };
        if let Some((range, text)) = r {
            tab.text = text;
            st.cursor.set_char_range(Some(range));
            st.set_undoer(u);
            st.store(ctx, id);
            tab.changed();
            tab.scroll_to_cursor = true;
            tab.focus = true;
        }
    }

    pub fn can_undo(&self, ctx: &egui::Context, redo: bool) -> bool {
        let tab = &self.tabs[self.active];
        let Some(st) = TextEditState::load(ctx, tab.editor_id()) else { return false };
        let u = st.undoer();
        let cur = st.cursor.char_range().unwrap_or(CCursorRange::one(CCursor::new(0)));
        let current = (cur, tab.text.clone());
        if redo {
            u.has_redo(&current)
        } else {
            u.has_undo(&current)
        }
    }

    pub fn goto_line(&mut self, line: usize) {
        let tab = self.tab();
        let mut ci = 0;
        let mut l = 1;
        for ch in tab.text.chars() {
            if l >= line {
                break;
            }
            if ch == '\n' {
                l += 1;
            }
            ci += 1;
        }
        tab.select(ci, ci);
    }

    /// Ausgewählte Zeilen duplizieren (Strg+D).
    pub fn duplicate_line(&mut self) {
        let tab = self.tab();
        let (a, b) = (tab.cursor.0.min(tab.cursor.1), tab.cursor.0.max(tab.cursor.1));
        let (ba, bb) = (char_to_byte(&tab.text, a), char_to_byte(&tab.text, b));
        let ls = tab.text[..ba].rfind('\n').map(|p| p + 1).unwrap_or(0);
        let le = tab.text[bb..].find('\n').map(|p| bb + p).unwrap_or(tab.text.len());
        let block = tab.text[ls..le].to_string();
        let mut text = tab.text.clone();
        text.insert_str(le, &format!("\n{block}"));
        let shift = block.chars().count() + 1;
        self.set_text(text, (tab_cursor_shift(a, shift), tab_cursor_shift(b, shift)));
    }

    // -----------------------------------------------------------------------
    // Suchen und Ersetzen

    fn regex(&self) -> Result<regex::Regex, String> {
        let q = &self.find.query;
        let mut pat = if self.s.regex { q.clone() } else { regex::escape(q) };
        if self.s.whole_word {
            pat = format!(r"\b(?:{pat})\b");
        }
        regex::RegexBuilder::new(&pat)
            .case_insensitive(!self.s.match_case)
            .multi_line(true)
            .size_limit(1 << 24)
            .build()
            .map_err(|e| e.to_string().lines().last().unwrap_or("").trim().to_string())
    }

    /// Anzahl Treffer (zwischengespeichert).
    pub fn match_count(&mut self) -> Result<usize, String> {
        if self.find.query.is_empty() {
            return Ok(0);
        }
        let mut h = std::hash::DefaultHasher::new();
        (&self.find.query, self.s.match_case, self.s.whole_word, self.s.regex, self.tabs[self.active].id, self.tabs[self.active].rev).hash(&mut h);
        let key = h.finish();
        if let Some((k, r)) = &self.find.count {
            if *k == key {
                return r.clone();
            }
        }
        let r = self.regex().map(|re| re.find_iter(&self.tabs[self.active].text).filter(|m| !m.is_empty()).take(1_000_000).count());
        self.find.count = Some((key, r.clone()));
        r
    }

    pub fn find_next(&mut self, forward: bool, ctx: &egui::Context) -> bool {
        if self.find.query.is_empty() {
            return false;
        }
        let re = match self.regex() {
            Ok(r) => r,
            Err(e) => {
                self.find.message = e;
                return false;
            }
        };
        let tab = &self.tabs[self.active];
        let (a, b) = (tab.cursor.0.min(tab.cursor.1), tab.cursor.0.max(tab.cursor.1));
        let text = &tab.text;
        let (ba, bb) = (char_to_byte(text, a), char_to_byte(text, b));
        let mut wrapped = false;
        let hit = if forward {
            let from = if bb > ba { bb } else { ba };
            match re.find_iter(text).find(|m| m.start() >= from && !m.is_empty()) {
                Some(m) => Some((m.start(), m.end())),
                None => {
                    wrapped = true;
                    re.find_iter(text).find(|m| !m.is_empty()).map(|m| (m.start(), m.end()))
                }
            }
        } else {
            let before = re.find_iter(&text[..ba]).filter(|m| !m.is_empty()).last();
            match before {
                Some(m) => Some((m.start(), m.end())),
                None => {
                    wrapped = true;
                    re.find_iter(text).filter(|m| !m.is_empty()).last().map(|m| (m.start(), m.end()))
                }
            }
        };
        match hit {
            Some((s, e)) => {
                let (cs, ce) = (byte_to_char(text, s), byte_to_char(text, e));
                let tab = &mut self.tabs[self.active];
                tab.pending_sel = Some((ce, cs));
                tab.cursor = (ce, cs);
                tab.scroll_to_cursor = true;
                tab.hit = Some((cs, ce));
                self.find.message = if wrapped {
                    if forward {
                        t("Vom Anfang an weitergesucht", "Wrapped to the beginning").into()
                    } else {
                        t("Vom Ende an weitergesucht", "Wrapped to the end").into()
                    }
                } else {
                    String::new()
                };
                ctx.request_repaint();
                true
            }
            None => {
                self.find.message = t("Nicht gefunden", "Not found").into();
                self.tabs[self.active].hit = None;
                false
            }
        }
    }

    pub fn replace_one(&mut self, ctx: &egui::Context) {
        let Ok(re) = self.regex() else {
            self.find_next(true, ctx);
            return;
        };
        let tab = &self.tabs[self.active];
        let (a, b) = (tab.cursor.0.min(tab.cursor.1), tab.cursor.0.max(tab.cursor.1));
        let (ba, bb) = (char_to_byte(&tab.text, a), char_to_byte(&tab.text, b));
        // Ist die Auswahl genau ein Treffer? Dann ersetzen.
        let m = re.find_at(&tab.text, ba).filter(|m| m.start() == ba && m.end() == bb && bb > ba);
        if let Some(m) = m {
            let rep = if self.s.regex {
                let caps = re.captures_at(&tab.text, ba).unwrap();
                let mut out = String::new();
                caps.expand(&self.find.replacement, &mut out);
                out
            } else {
                self.find.replacement.clone()
            };
            let mut text = tab.text.clone();
            text.replace_range(m.start()..m.end(), &rep);
            let end = a + rep.chars().count();
            self.set_text(text, (end, end));
            self.tabs[self.active].cursor = (end, end);
        }
        self.find_next(true, ctx);
    }

    pub fn replace_all(&mut self, ctx: &egui::Context) {
        let re = match self.regex() {
            Ok(r) => r,
            Err(e) => {
                self.find.message = e;
                return;
            }
        };
        let tab = &self.tabs[self.active];
        let n = re.find_iter(&tab.text).filter(|m| !m.is_empty()).count();
        if n == 0 {
            self.find.message = t("Nicht gefunden", "Not found").into();
            return;
        }
        let new = if self.s.regex {
            re.replace_all(&tab.text, self.find.replacement.as_str()).into_owned()
        } else {
            re.replace_all(&tab.text, regex::NoExpand(&self.find.replacement)).into_owned()
        };
        let c = tab.cursor.0.min(new.chars().count());
        self.set_text(new, (c, c));
        self.find.message = format!("{n} {}", t("ersetzt", "replaced"));
        self.set_status(format!("{n} {}", t("Stellen ersetzt", "occurrences replaced")), ctx);
    }

    pub fn open_find(&mut self, replace: bool) {
        self.find.open = true;
        self.find.replace = replace;
        self.find.focus = true;
        self.find.message.clear();
        // Auswahl (einzeilig) als Suchbegriff übernehmen
        let tab = &self.tabs[self.active];
        let (a, b) = (tab.cursor.0.min(tab.cursor.1), tab.cursor.0.max(tab.cursor.1));
        if b > a && b - a < 200 {
            let (ba, bb) = (char_to_byte(&tab.text, a), char_to_byte(&tab.text, b));
            let sel = &tab.text[ba..bb];
            if !sel.contains('\n') {
                self.find.query = if self.s.regex { regex::escape(sel) } else { sel.to_string() };
            }
        }
    }

    // -----------------------------------------------------------------------

    pub fn lang_switch(&mut self, l: Option<Lang>) {
        i18n::set(l.unwrap_or_else(i18n::system));
        self.s.lang = l;
        self.title.clear();
    }

    pub fn print(&mut self, ctx: &egui::Context) {
        let tab = &self.tabs[self.active];
        let path = std::env::temp_dir().join(format!("SpeedyPad-{}", tab.name().replace(['\\', '/', ':'], "_")));
        let path = if path.extension().is_none() { path.with_extension("txt") } else { path };
        // Windows-Editor: UTF-8 mit BOM und CRLF; CUPS: reines UTF-8
        let bytes = if cfg!(windows) {
            let mut b = vec![0xEF, 0xBB, 0xBF];
            b.extend_from_slice(tab.text.replace('\n', "\r\n").as_bytes());
            b
        } else {
            tab.text.as_bytes().to_vec()
        };
        if std::fs::write(&path, bytes).is_ok() && winsys::print_file(&path) {
            self.set_status(t("Wird auf dem Standarddrucker gedruckt …", "Printing on the default printer …"), ctx);
        } else {
            self.error = Some(t("Drucken ist fehlgeschlagen.", "Printing failed.").into());
        }
    }

    /// Pfad des aktiven Tabs, falls es ein ausführbares Skript ist (Windows .bat/.cmd/.ps1, sonst .sh/.py …).
    pub fn runnable(&self) -> Option<PathBuf> {
        let p = self.tabs[self.active].path.as_ref()?;
        let ext = p.extension()?.to_string_lossy().to_ascii_lowercase();
        winsys::runnable_ext(&ext).then(|| p.clone())
    }

    /// Skript speichern und in einem eigenen Konsolenfenster ausführen (bleibt danach offen).
    pub fn run_script(&mut self, ctx: &egui::Context) {
        let Some(path) = self.runnable() else { return };
        if self.tabs[self.active].dirty && !self.save(self.active, false) {
            return;
        }
        if let Err(e) = winsys::run_script(&path) {
            self.error = Some(format!("{}\n{e}", t("Das Skript konnte nicht gestartet werden.", "The script could not be started.")));
        } else {
            self.set_status(t("Skript in neuem Fenster gestartet", "Script started in a new window"), ctx);
        }
    }

    fn sync(&mut self, ctx: &egui::Context) {
        if self.s != self.s_saved && !self.demo {
            settings::save(&self.s);
            self.s_saved = self.s.clone();
        }
        let tab = &self.tabs[self.active];
        let name = match &tab.path {
            Some(p) => format!("{} ({})", tab.name(), p.parent().map(|d| d.display().to_string()).unwrap_or_default()),
            None => tab.name(),
        };
        let title = format!("{}{} – SpeedyPad", if tab.dirty { "• " } else { "" }, name);
        if title != self.title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.title = title;
        }
    }

    /// Für Website-Screenshots: SPEEDYPAD_DEMO=xml|csv|bat|find
    fn demo(&mut self, which: &str, ctx: &egui::Context) {
        let de = i18n::get() == Lang::De;
        let samples: [(&str, &str); 4] = [
            ("config.xml", include_str!("../assets/demo/config.xml")),
            (if de { "kunden.csv" } else { "customers.csv" }, if de { include_str!("../assets/demo/kunden.csv") } else { include_str!("../assets/demo/customers.csv") }),
            ("backup.cmd", include_str!("../assets/demo/backup.cmd")),
            (if de { "notizen.txt" } else { "notes.txt" }, if de { include_str!("../assets/demo/notizen.txt") } else { include_str!("../assets/demo/notes.txt") }),
        ];
        // Neutraler Ordner (ohne Benutzernamen), da Titel- und Statusleiste den Pfad zeigen
        let public = std::env::var("PUBLIC").unwrap_or_else(|_| r"C:\Users\Public".into());
        let dir = PathBuf::from(public).join("Documents").join("SpeedyPad");
        let _ = std::fs::create_dir_all(&dir);
        for (name, content) in samples {
            let p = dir.join(name);
            let _ = std::fs::write(&p, content.replace('\n', "\r\n"));
            self.open_path(&p);
        }
        self.active = match which {
            "csv" => 1,
            "bat" | "find" => 2,
            "txt" => 3,
            _ => 0,
        };
        if which == "find" {
            // gleicher Weg wie Strg+H (inkl. Fokus auf das Suchfeld)
            self.open_find(true);
            self.find.query = "robocopy".into();
            self.find.replacement = "xcopy".into();
            self.find_next(true, ctx);
        }
        if which == "txt" {
            let t = &mut self.tabs[3];
            t.text.push_str(if de { "\n- Katzenfutter nachbestellen" } else { "\n- Reorder cat food" });
            t.changed();
        }
    }
}

fn tab_cursor_shift(c: usize, shift: usize) -> usize {
    c + shift
}

fn same_file(a: &Path, b: &Path) -> bool {
    a == b || a.to_string_lossy().eq_ignore_ascii_case(&b.to_string_lossy())
}

impl eframe::App for App {
    fn save(&mut self, _storage: &mut dyn eframe::Storage) {
        self.persist(f64::MAX, true);
    }

    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if !self.ppp_fixed {
            self.ppp_fixed = true;
            // Für Screenshots: feste Skalierung (SPEEDYPAD_PPP=1)
            if let Some(ppp) = std::env::var("SPEEDYPAD_PPP").ok().and_then(|v| v.parse::<f32>().ok()) {
                let native = ctx.native_pixels_per_point().unwrap_or(1.0);
                ctx.set_zoom_factor(ppp / native);
            }
        }
        let now = ctx.input(|i| i.time);
        // Dateien aus weiteren Starts / „Edit with SpeedyPad“
        for p in instance::take() {
            self.open_path(&p);
        }
        // Dateien hineinziehen
        let files: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).filter(|p| !p.as_os_str().is_empty()).collect());
        for f in files {
            self.open_path(&f);
        }
        let focused = ctx.input(|i| i.focused);
        if focused && now - self.last_disk_check > 1.5 {
            self.last_disk_check = now;
            self.check_disk(ctx);
        }
        if ctx.input(|i| i.viewport().close_requested()) {
            // Beim Schließen nie fragen: Ungespeichertes bleibt in der Sitzung erhalten
            self.persist(now, true);
        } else {
            self.persist(now, false);
        }
        if !self.status.is_empty() && now > self.status_until {
            self.status.clear();
        }
        // Sicherung regelmäßig, auch ohne Eingaben
        ctx.request_repaint_after(std::time::Duration::from_secs(2));
        self.sync(ctx);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.shortcuts(ui.ctx());
        self.draw(ui);
    }
}
