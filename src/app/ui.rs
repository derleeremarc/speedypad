//! Leisten, Tabs, Editor und Dialoge.
//!
//! Gestaltung wie SpeedyPDF: ruhige, kühle Leisten; dezentes Hellgelb kennzeichnet nur den
//! aktiven Zustand (Tab, Umschalter, Hauptknopf).

use super::*;
use egui::text::{LayoutJob, TextFormat};
use egui::{
    pos2, vec2, Align, Align2, Button, Color32, CornerRadius, CursorIcon, FontFamily, FontId, Frame, Id, Key, Layout, Margin,
    Modifiers, Rect, RichText, ScrollArea, Sense, Stroke, StrokeKind, TextStyle, Ui, WidgetText,
};
use syntax::Kind;

// ---------------------------------------------------------------------------
// Farben

/// Dezentes Hellgelb (Flächen mit dunkler Schrift)
pub const ACCENT: Color32 = Color32::from_rgb(247, 229, 164);
/// Gold für Linien, Punkte und Text-Akzente
pub const ACCENT_DARK: Color32 = Color32::from_rgb(176, 132, 20);
pub const ACCENT_LINE: Color32 = Color32::from_rgb(224, 184, 74);
pub const SELECTION: Color32 = Color32::from_rgb(251, 236, 184);
pub const INK: Color32 = Color32::from_rgb(35, 38, 43);
pub const MUTED: Color32 = Color32::from_rgb(107, 112, 121);
pub const LINE: Color32 = Color32::from_rgb(222, 224, 229);
pub const CHROME: Color32 = Color32::from_rgb(247, 248, 250);
pub const RAIL: Color32 = Color32::from_rgb(237, 238, 242);
pub const SEGMENT: Color32 = Color32::from_rgb(232, 234, 238);
pub const HOVER: Color32 = Color32::from_rgb(232, 234, 238);
pub const GUTTER: Color32 = Color32::from_rgb(160, 165, 174);
pub const CURRENT_LINE: Color32 = Color32::from_rgb(255, 252, 241);
pub const HIT: Color32 = Color32::from_rgb(255, 204, 160);
pub const WARN_SOFT: Color32 = Color32::from_rgb(255, 243, 224);

/// Farbe einer Syntax-Art.
pub fn kind_color(k: Kind) -> Color32 {
    match k {
        Kind::Normal => INK,
        Kind::Comment => Color32::from_rgb(56, 142, 60),
        Kind::String => Color32::from_rgb(163, 21, 21),
        Kind::Keyword => Color32::from_rgb(0, 51, 179),
        Kind::Number => Color32::from_rgb(176, 90, 0),
        Kind::Tag => Color32::from_rgb(0, 51, 179),
        Kind::Attr => Color32::from_rgb(135, 16, 148),
        Kind::Punct => MUTED,
        Kind::Variable => Color32::from_rgb(135, 16, 148),
        Kind::Label => Color32::from_rgb(2, 119, 189),
        Kind::Key => Color32::from_rgb(135, 16, 148),
        Kind::Entity => Color32::from_rgb(176, 90, 0),
        Kind::Heading => Color32::from_rgb(2, 119, 189),
        Kind::Emphasis => Color32::from_rgb(0, 51, 179),
        Kind::Code => Color32::from_rgb(163, 21, 21),
        Kind::Error => Color32::from_rgb(198, 40, 40),
        Kind::Warning => Color32::from_rgb(230, 81, 0),
        Kind::Info => Color32::from_rgb(2, 119, 189),
        Kind::Muted => Color32::from_rgb(140, 145, 153),
        Kind::Column(c) => {
            const C: [Color32; 8] = [
                Color32::from_rgb(21, 101, 192),
                Color32::from_rgb(198, 40, 40),
                Color32::from_rgb(46, 125, 50),
                Color32::from_rgb(106, 27, 154),
                Color32::from_rgb(239, 108, 0),
                Color32::from_rgb(0, 131, 143),
                Color32::from_rgb(173, 20, 87),
                Color32::from_rgb(93, 64, 55),
            ];
            C[c as usize % C.len()]
        }
    }
}

// ---------------------------------------------------------------------------
// Symbole: Windows Segoe Fluent Icons / MDL2 Assets, macOS/Linux mitgelieferte Material Icons

macro_rules! icon {
    ($name:ident, $win:literal, $other:literal) => {
        #[cfg(windows)]
        const $name: &str = $win;
        #[cfg(not(windows))]
        const $name: &str = $other;
    };
}


icon!(IC_MENU, "\u{E700}", "\u{E5D2}");
icon!(IC_NEW, "\u{E8A5}", "\u{E89C}");
icon!(IC_OPEN, "\u{E8E5}", "\u{E2C8}");
icon!(IC_SAVE, "\u{E74E}", "\u{E161}");
icon!(IC_SAVE_AS, "\u{E792}", "\u{EB60}");
icon!(IC_SAVE_ALL, "\u{EA35}", "\u{E877}");
icon!(IC_PRINT, "\u{E749}", "\u{E8AD}");
icon!(IC_UNDO, "\u{E7A7}", "\u{E166}");
icon!(IC_REDO, "\u{E7A6}", "\u{E15A}");
icon!(IC_SEARCH, "\u{E721}", "\u{E8B6}");
icon!(IC_REPLACE, "\u{E8AB}", "\u{E881}");
icon!(IC_GOTO, "\u{E8FD}", "\u{E5C8}");
icon!(IC_RUN, "\u{E768}", "\u{E037}");
icon!(IC_WRAP, "\u{E751}", "\u{E25B}");
icon!(IC_CLOSE, "\u{E711}", "\u{E5CD}");
icon!(IC_ADD, "\u{E710}", "\u{E145}");
icon!(IC_PAGE, "\u{E7C3}", "\u{E873}");
icon!(IC_UP, "\u{E74A}", "\u{E316}");
icon!(IC_DOWN, "\u{E74B}", "\u{E313}");
icon!(IC_LANG, "\u{F2B7}", "\u{E894}");
icon!(IC_STAR, "\u{E734}", "\u{E83A}");
icon!(IC_CHECK, "\u{E73E}", "\u{E5CA}");
icon!(IC_INFO, "\u{E946}", "\u{E88F}");
icon!(IC_FOLDER, "\u{E838}", "\u{E2C7}");
icon!(IC_COPY, "\u{E8C8}", "\u{E14D}");
icon!(IC_RELOAD, "\u{E72C}", "\u{E5D5}");
icon!(IC_WARN, "\u{E7BA}", "\u{E002}");
icon!(IC_ZOOM_IN, "\u{E8A3}", "\u{E8FF}");
icon!(IC_ZOOM_OUT, "\u{E71F}", "\u{E900}");
icon!(IC_HISTORY, "\u{E81C}", "\u{E889}");
icon!(IC_NUMBERS, "\u{E9D5}", "\u{E242}");

fn icon_family() -> FontFamily {
    FontFamily::Name("icons".into())
}

fn strong() -> FontFamily {
    FontFamily::Name("strong".into())
}

/// Symbol + Text in einer Zeile.
pub fn il(icon: &str, text: &str) -> WidgetText {
    il_c(icon, text, INK)
}

pub fn il_c(icon: &str, text: &str, color: Color32) -> WidgetText {
    let mut job = LayoutJob::default();
    job.append(icon, 0.0, TextFormat { font_id: FontId::new(15.0, icon_family()), color, valign: Align::Center, ..Default::default() });
    if !text.is_empty() {
        job.append(text, 7.0, TextFormat { font_id: FontId::proportional(14.0), color, valign: Align::Center, ..Default::default() });
    }
    job.into()
}

fn icon_btn(ui: &mut Ui, icon: &str, tip: impl Into<WidgetText>) -> egui::Response {
    ui.add(Button::new(il(icon, "")).min_size(vec2(32.0, 30.0))).on_hover_text(tip)
}

fn vsep(ui: &mut Ui) {
    ui.add_space(4.0);
    let (r, _) = ui.allocate_exact_size(vec2(1.0, 22.0), Sense::hover());
    ui.painter().rect_filled(r, 0.0, LINE);
    ui.add_space(4.0);
}

fn heading(text: &str) -> RichText {
    RichText::new(text).family(strong()).size(17.0).color(INK)
}

fn primary(text: &str) -> Button<'static> {
    Button::new(RichText::new(text.to_string()).color(INK)).fill(ACCENT).stroke(Stroke::new(1.0, ACCENT_LINE)).min_size(vec2(96.0, 30.0))
}

fn secondary(text: &str) -> Button<'static> {
    Button::new(RichText::new(text.to_string()).color(INK)).fill(Color32::WHITE).stroke(Stroke::new(1.0, LINE)).min_size(vec2(96.0, 30.0))
}

/// Text mit Tastenkürzeln in der Sprache und Schreibweise des Systems
/// (macOS: ⌘ statt Strg, ⇧ statt Umschalt, ⌥ statt Alt).
fn tk(de: &'static str, en: &'static str) -> String {
    mac_keys(t(de, en))
}

#[cfg(target_os = "macos")]
fn mac_keys(s: &str) -> String {
    use std::sync::OnceLock;
    static RE: OnceLock<regex::Regex> = OnceLock::new();
    let re = RE.get_or_init(|| regex::Regex::new(r"((?:Strg|Ctrl|Umschalt|Shift|Alt)\+)+").unwrap());
    re.replace_all(s, |c: &regex::Captures| {
        let m = &c[0];
        let mut out = String::new();
        // Reihenfolge wie im Mac-Menü: ⌥ ⇧ ⌘
        if m.contains("Alt+") {
            out.push('⌥');
        }
        if m.contains("Umschalt+") || m.contains("Shift+") {
            out.push('⇧');
        }
        if m.contains("Strg+") || m.contains("Ctrl+") {
            out.push('⌘');
        }
        out
    })
    .replace("Mausrad", " Mausrad")
    .replace("wheel", " wheel")
}

#[cfg(not(target_os = "macos"))]
fn mac_keys(s: &str) -> String {
    s.to_string()
}

fn de() -> bool {
    i18n::get() == Lang::De
}

// ---------------------------------------------------------------------------
// Schriften und Stil

pub fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let f = system_fonts();

    if let Some(ui) = f.ui {
        fonts.font_data.insert("ui".into(), Arc::new(ui));
        fonts.families.entry(FontFamily::Proportional).or_default().insert(0, "ui".into());
    }
    let prop: Vec<String> = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    if let Some(mono) = f.mono {
        fonts.font_data.insert("mono".into(), Arc::new(mono));
        fonts.families.entry(FontFamily::Monospace).or_default().insert(0, "mono".into());
    }
    let mut strong_fam = prop.clone();
    if let Some(b) = f.bold {
        fonts.font_data.insert("strong".into(), Arc::new(b));
        strong_fam.insert(0, "strong".into());
    }
    fonts.families.insert(strong(), strong_fam);
    let mut icons = prop.clone();
    if let Some(i) = f.icons {
        fonts.font_data.insert("icons".into(), Arc::new(i));
        icons.insert(0, "icons".into());
    }
    fonts.families.insert(icon_family(), icons);
    // Zeichen, die in den Hauptschriften fehlen (Symbole, Asiatisch, Emoji)
    for (i, extra) in f.extra.into_iter().enumerate() {
        let key = format!("extra{i}");
        fonts.font_data.insert(key.clone(), Arc::new(extra));
        fonts.families.entry(FontFamily::Proportional).or_default().push(key.clone());
        fonts.families.entry(FontFamily::Monospace).or_default().push(key);
    }
    ctx.set_fonts(fonts);
}

struct SysFonts {
    ui: Option<egui::FontData>,
    bold: Option<egui::FontData>,
    mono: Option<egui::FontData>,
    icons: Option<egui::FontData>,
    extra: Vec<egui::FontData>,
}

#[cfg(not(windows))]
fn read_first(paths: &[&str]) -> Option<egui::FontData> {
    paths.iter().find_map(|p| std::fs::read(p).ok()).map(egui::FontData::from_owned)
}

/// Windows: Segoe UI (Variable), Cascadia Mono/Consolas, Segoe-Symbole
#[cfg(windows)]
fn system_fonts() -> SysFonts {
    let windir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
    let fdir = PathBuf::from(windir).join("Fonts");
    let read = |names: &[&str]| names.iter().find_map(|n| std::fs::read(fdir.join(n)).ok()).map(egui::FontData::from_owned);
    SysFonts {
        ui: read(&["SegUIVar.ttf", "segoeui.ttf"]),
        bold: read(&["segoeuib.ttf"]),
        mono: read(&["CascadiaMono.ttf", "consola.ttf"]),
        icons: read(&["SegoeIcons.ttf", "segmdl2.ttf"]),
        extra: [&["seguisym.ttf"][..], &["msyh.ttc", "YuGothR.ttc", "malgun.ttf"][..], &["seguiemj.ttf"][..]].iter().filter_map(|n| read(n)).collect(),
    }
}

/// macOS: San Francisco und SF Mono (sonst Menlo); Symbole: mitgelieferte Material Icons
#[cfg(target_os = "macos")]
fn system_fonts() -> SysFonts {
    SysFonts {
        ui: read_first(&["/System/Library/Fonts/SFNS.ttf", "/System/Library/Fonts/Helvetica.ttc"]),
        bold: Some(egui::FontData::from_static(include_bytes!("../../assets/fonts/LiberationSans-Bold.ttf"))),
        mono: read_first(&["/System/Library/Fonts/SFNSMono.ttf", "/System/Library/Fonts/Menlo.ttc"]),
        icons: Some(egui::FontData::from_static(include_bytes!("../../assets/fonts/MaterialIcons-Regular.ttf"))),
        extra: [
            &["/System/Library/Fonts/Apple Symbols.ttf"][..],
            &["/System/Library/Fonts/PingFang.ttc", "/System/Library/Fonts/Hiragino Sans GB.ttc"][..],
        ]
        .iter()
        .filter_map(|p| read_first(p))
        .collect(),
    }
}

/// Linux: Schriften des Systems (fontconfig), sonst Noto/DejaVu, sonst die mitgelieferte Liberation Sans
#[cfg(all(unix, not(target_os = "macos")))]
fn system_fonts() -> SysFonts {
    let fc = |pattern: &str| -> Option<egui::FontData> {
        let out = std::process::Command::new("fc-match").args(["-f", "%{file}", pattern]).output().ok()?;
        let path = String::from_utf8_lossy(&out.stdout).into_owned();
        (path.ends_with(".ttf") || path.ends_with(".otf")).then_some(())?;
        std::fs::read(path).ok().map(egui::FontData::from_owned)
    };
    let ui = fc("sans-serif:style=Regular")
        .or_else(|| read_first(&["/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf", "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", "/usr/share/fonts/dejavu/DejaVuSans.ttf"]))
        .unwrap_or_else(|| egui::FontData::from_static(include_bytes!("../../assets/fonts/LiberationSans-Regular.ttf")));
    SysFonts {
        ui: Some(ui),
        bold: Some(egui::FontData::from_static(include_bytes!("../../assets/fonts/LiberationSans-Bold.ttf"))),
        mono: fc("monospace:style=Regular")
            .or_else(|| read_first(&["/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf", "/usr/share/fonts/dejavu/DejaVuSansMono.ttf"])),
        icons: Some(egui::FontData::from_static(include_bytes!("../../assets/fonts/MaterialIcons-Regular.ttf"))),
        extra: [&["/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", "/usr/share/fonts/dejavu/DejaVuSans.ttf"][..]].iter().filter_map(|p| read_first(p)).collect(),
    }
}

pub fn setup_style(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Light);
    ctx.options_mut(|o| o.zoom_with_keyboard = false);
    ctx.style_mut_of(egui::Theme::Light, |s| {
        s.spacing.item_spacing = vec2(6.0, 4.0);
        s.spacing.button_padding = vec2(8.0, 5.0);
        s.spacing.interact_size.y = 28.0;
        s.spacing.menu_margin = Margin::same(6);
        s.text_styles.insert(TextStyle::Body, FontId::proportional(14.0));
        s.text_styles.insert(TextStyle::Button, FontId::proportional(14.0));
        s.text_styles.insert(TextStyle::Small, FontId::proportional(12.0));
        s.text_styles.insert(TextStyle::Heading, FontId::new(20.0, strong()));

        let v = &mut s.visuals;
        v.panel_fill = CHROME;
        v.window_fill = Color32::WHITE;
        v.extreme_bg_color = Color32::WHITE;
        v.faint_bg_color = RAIL;
        v.hyperlink_color = ACCENT_DARK;
        v.window_corner_radius = CornerRadius::same(10);
        v.menu_corner_radius = CornerRadius::same(8);
        v.window_stroke = Stroke::new(1.0, LINE);
        v.selection.bg_fill = SELECTION;
        v.selection.stroke = Stroke::new(1.5, ACCENT_DARK);
        v.text_cursor.stroke = Stroke::new(2.0, INK);

        let r6 = CornerRadius::same(6);
        let w = &mut v.widgets;
        w.noninteractive.fg_stroke = Stroke::new(1.0, INK);
        w.noninteractive.bg_stroke = Stroke::new(1.0, LINE);
        w.noninteractive.corner_radius = r6;

        w.inactive.weak_bg_fill = Color32::TRANSPARENT;
        w.inactive.bg_fill = SEGMENT;
        w.inactive.bg_stroke = Stroke::NONE;
        w.inactive.fg_stroke = Stroke::new(1.0, INK);
        w.inactive.corner_radius = r6;

        w.hovered.weak_bg_fill = HOVER;
        w.hovered.bg_fill = HOVER;
        w.hovered.bg_stroke = Stroke::new(1.0, Color32::from_rgb(205, 208, 214));
        w.hovered.fg_stroke = Stroke::new(1.5, INK);
        w.hovered.corner_radius = r6;
        w.hovered.expansion = 0.0;

        w.active.weak_bg_fill = LINE;
        w.active.bg_fill = LINE;
        w.active.bg_stroke = Stroke::new(1.0, Color32::from_rgb(190, 194, 201));
        w.active.fg_stroke = Stroke::new(1.5, INK);
        w.active.corner_radius = r6;
        w.active.expansion = 0.0;

        w.open.weak_bg_fill = HOVER;
        w.open.bg_fill = HOVER;
        w.open.corner_radius = r6;
    });
}

// ---------------------------------------------------------------------------
// Text setzen (mit Hervorhebung, zwischengespeichert)

fn build_job(text: &str, lang: syntax::Lang, size: f32, wrap: f32) -> LayoutJob {
    let font = FontId::monospace(size);
    let fmt = |k: Kind| TextFormat { font_id: font.clone(), color: kind_color(k), italics: k == Kind::Comment && size >= 11.0, ..Default::default() };
    let mut job = LayoutJob { text: text.to_string(), ..Default::default() };
    job.wrap.max_width = wrap;
    let spans = if text.len() <= MAX_HIGHLIGHT { syntax::highlight(text, lang) } else { vec![] };
    let mut pos = 0;
    let add = |job: &mut LayoutJob, a: usize, b: usize, k: Kind| {
        if b > a {
            job.sections.push(egui::text::LayoutSection { leading_space: 0.0, byte_range: egui::text::ByteIndex(a)..egui::text::ByteIndex(b), format: fmt(k) });
        }
    };
    for (a, b, k) in spans {
        add(&mut job, pos, a, Kind::Normal);
        add(&mut job, a, b, k);
        pos = b;
    }
    add(&mut job, pos, text.len(), Kind::Normal);
    if job.sections.is_empty() {
        job.sections.push(egui::text::LayoutSection { leading_space: 0.0, byte_range: egui::text::ByteIndex(0)..egui::text::ByteIndex(0), format: fmt(Kind::Normal) });
    }
    job
}

/// Rechtecke eines Zeichenbereichs (für die Hervorhebung des Suchtreffers).
fn range_rects(galley: &egui::Galley, a: usize, b: usize) -> Vec<Rect> {
    let ra = galley.pos_from_cursor(CCursor::new(a));
    let rb = galley.pos_from_cursor(CCursor::new(b));
    if (ra.min.y - rb.min.y).abs() < 1.0 {
        return vec![Rect::from_min_max(ra.min, pos2(rb.max.x.max(ra.min.x + 2.0), ra.max.y))];
    }
    let mut out = vec![];
    for row in &galley.rows {
        let r = row.rect();
        if r.max.y <= ra.min.y + 0.5 || r.min.y >= rb.max.y - 0.5 {
            continue;
        }
        let x0 = if (r.min.y - ra.min.y).abs() < 1.0 { ra.min.x } else { r.min.x };
        let x1 = if (r.min.y - rb.min.y).abs() < 1.0 { rb.min.x } else { r.max.x + 6.0 };
        out.push(Rect::from_min_max(pos2(x0, r.min.y), pos2(x1.max(x0 + 2.0), r.max.y)));
    }
    out
}

// ===========================================================================

impl App {
    pub(super) fn draw(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        self.toolbar(ui);
        self.tab_bar(ui);
        if self.find.open {
            self.find_bar(ui);
        }
        self.status_bar(ui);
        if self.tabs[self.active].conflict.is_some() {
            self.conflict_bar(ui);
        }
        egui::CentralPanel::default().frame(Frame::new().fill(Color32::WHITE)).show(ui, |ui| {
            self.editor(ui);
        });
        self.dialogs(&ctx);
    }

    // -----------------------------------------------------------------------
    // Tastenkürzel (vor dem Editor, damit das Textfeld sie nicht bekommt)

    pub(super) fn shortcuts(&mut self, ctx: &egui::Context) {
        if self.ask.is_some() || self.ansi_problem.is_some() || self.error.is_some() || self.goto.is_some() || self.about {
            return;
        }
        let cmd = Modifiers::COMMAND;
        let cs = Modifiers::COMMAND | Modifiers::SHIFT;
        let k = |m: Modifiers, key: Key| ctx.input_mut(|i| i.consume_key(m, key));
        if k(cs, Key::S) {
            self.save(self.active, true);
        } else if k(cmd | Modifiers::ALT, Key::S) {
            self.save_all();
        } else if k(cmd, Key::S) {
            self.save(self.active, false);
        }
        if k(cs, Key::T) {
            self.reopen_closed();
        } else if k(cmd, Key::N) || k(cmd, Key::T) {
            self.new_tab();
        }
        if k(cmd, Key::O) {
            self.dialog_open();
        }
        if k(cmd, Key::W) || k(cmd, Key::F4) {
            self.close_tab(self.active);
        }
        let n = self.tabs.len();
        if k(cs, Key::Tab) || k(cmd, Key::PageUp) {
            self.switch_tab((self.active + n - 1) % n);
        } else if k(cmd, Key::Tab) || k(cmd, Key::PageDown) {
            self.switch_tab((self.active + 1) % n);
        }
        if k(cmd, Key::F) {
            self.open_find(false);
        }
        if k(cmd, Key::H) {
            self.open_find(true);
        }
        if k(cmd, Key::G) {
            self.goto = Some(String::new());
        }
        if k(cmd, Key::P) {
            self.print(ctx);
        }
        if k(cmd, Key::D) {
            self.duplicate_line();
        }
        if k(Modifiers::NONE, Key::F5) {
            self.run_script(ctx);
        }
        if k(Modifiers::ALT, Key::Z) {
            self.s.wrap = !self.s.wrap;
        }
        if k(Modifiers::SHIFT, Key::F3) {
            self.find_next(false, ctx);
        } else if k(Modifiers::NONE, Key::F3) {
            if self.find.query.is_empty() {
                self.open_find(false);
            } else {
                self.find_next(true, ctx);
            }
        }
        if self.find.open && k(Modifiers::NONE, Key::Escape) {
            self.find.open = false;
            self.tabs[self.active].hit = None;
            self.tabs[self.active].focus = true;
        }
        // Schriftgröße
        if k(cmd, Key::Plus) || k(cmd, Key::Equals) || k(cs, Key::Plus) {
            self.s.font_size = (self.s.font_size + 1.0).min(72.0);
        }
        if k(cmd, Key::Minus) {
            self.s.font_size = (self.s.font_size - 1.0).max(6.0);
        }
        if k(cmd, Key::Num0) {
            self.s.font_size = 14.0;
        }
    }

    // -----------------------------------------------------------------------
    // Werkzeugleiste

    fn toolbar(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        egui::Panel::top("toolbar").frame(Frame::new().fill(CHROME).inner_margin(Margin::symmetric(10, 7))).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                self.cat_menu(ui);
                ui.add_space(2.0);
                if icon_btn(ui, IC_NEW, tk("Neu (Strg+N)", "New (Ctrl+N)")).clicked() {
                    self.new_tab();
                }
                if icon_btn(ui, IC_OPEN, tk("Öffnen (Strg+O) – mehrere möglich", "Open (Ctrl+O) – several at once")).clicked() {
                    self.dialog_open();
                }
                let tip = tk("Speichern (Strg+S)\nSpeichern unter: Strg+Umschalt+S", "Save (Ctrl+S)\nSave as: Ctrl+Shift+S");
                if icon_btn(ui, IC_SAVE, tip).clicked() {
                    self.save(self.active, false);
                }
                let any_dirty = self.tabs.iter().filter(|t| t.dirty).count() > 1;
                if ui.add_enabled_ui(any_dirty, |ui| icon_btn(ui, IC_SAVE_ALL, tk("Alle speichern (Strg+Alt+S)", "Save all (Ctrl+Alt+S)"))).inner.clicked() {
                    self.save_all();
                }
                if icon_btn(ui, IC_PRINT, tk("Drucken auf dem Standarddrucker (Strg+P)", "Print on the default printer (Ctrl+P)")).clicked() {
                    self.print(&ctx);
                }
                vsep(ui);
                let can_undo = self.can_undo(&ctx, false);
                let can_redo = self.can_undo(&ctx, true);
                if ui.add_enabled_ui(can_undo, |ui| icon_btn(ui, IC_UNDO, tk("Rückgängig (Strg+Z)", "Undo (Ctrl+Z)"))).inner.clicked() {
                    self.undo_redo(&ctx, false);
                }
                if ui.add_enabled_ui(can_redo, |ui| icon_btn(ui, IC_REDO, tk("Wiederholen (Strg+Y)", "Redo (Ctrl+Y)"))).inner.clicked() {
                    self.undo_redo(&ctx, true);
                }
                vsep(ui);
                let narrow = ui.available_width() < 380.0;
                let on = self.find.open && !self.find.replace;
                let b = Button::selectable(on, il(IC_SEARCH, if narrow { "" } else { t("Suchen", "Find") })).min_size(vec2(32.0, 30.0));
                if ui.add(b).on_hover_text(tk("Suchen (Strg+F), weitersuchen mit F3", "Find (Ctrl+F), find next with F3")).clicked() {
                    if on {
                        self.find.open = false;
                    } else {
                        self.open_find(false);
                    }
                }
                let on = self.find.open && self.find.replace;
                let b = Button::selectable(on, il(IC_REPLACE, if narrow { "" } else { t("Ersetzen", "Replace") })).min_size(vec2(32.0, 30.0));
                if ui.add(b).on_hover_text(tk("Ersetzen (Strg+H)", "Replace (Ctrl+H)")).clicked() {
                    if on {
                        self.find.open = false;
                    } else {
                        self.open_find(true);
                    }
                }
                if icon_btn(ui, IC_GOTO, tk("Gehe zu Zeile (Strg+G)", "Go to line (Ctrl+G)")).clicked() {
                    self.goto = Some(String::new());
                }
                if self.runnable().is_some() {
                    vsep(ui);
                    let b = Button::new(il(IC_RUN, if narrow { "" } else { t("Ausführen", "Run") })).min_size(vec2(32.0, 30.0));
                    let tip = t("Speichern und in einem neuen Konsolenfenster ausführen (F5)", "Save and run in a new console window (F5)");
                    if ui.add(b).on_hover_text(tip).clicked() {
                        self.run_script(&ctx);
                    }
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let wrap = self.s.wrap;
                    let col = INK;
                    let b = Button::new(il_c(IC_WRAP, if narrow { "" } else { t("Zeilenumbruch", "Word wrap") }, col))
                        .fill(if wrap { ACCENT } else { Color32::TRANSPARENT })
                        .min_size(vec2(32.0, 30.0));
                    if ui.add(b).on_hover_text(t("Lange Zeilen am Fensterrand umbrechen (Alt+Z)", "Wrap long lines at the window edge (Alt+Z)")).clicked() {
                        self.s.wrap = !wrap;
                    }
                });
            });
        });
    }

    fn cat_menu(&mut self, ui: &mut Ui) {
        let btn = match &self.logo {
            Some(tex) => Button::image(egui::Image::new(tex).fit_to_exact_size(vec2(24.0, 24.0))),
            None => Button::new(il(IC_MENU, "")),
        };
        egui::containers::menu::MenuButton::from_button(btn.min_size(vec2(36.0, 30.0)))
            .ui(ui, |ui| {
                ui.set_min_width(260.0);
                self.main_menu(ui);
            })
            .0
            .on_hover_text(t("Menü", "Menu"));
    }

    fn main_menu(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        if ui.button(il(IC_NEW, t("Neu", "New"))).clicked() {
            ui.close();
            self.new_tab();
        }
        if ui.button(il(IC_OPEN, t("Öffnen …", "Open …"))).clicked() {
            ui.close();
            self.dialog_open();
        }
        ui.menu_button(il(IC_HISTORY, t("Zuletzt geöffnet", "Recent files")), |ui| {
            if self.s.recent.is_empty() {
                ui.label(RichText::new(t("Noch keine Dateien", "No files yet")).color(MUTED));
            }
            let mut open = None;
            for r in &self.s.recent {
                let name = r.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| r.display().to_string());
                if ui.button(name).on_hover_text(r.display().to_string()).clicked() {
                    open = Some(r.clone());
                }
            }
            if let Some(p) = open {
                ui.close();
                self.open_path(&p);
            }
        });
        if ui.button(il(IC_SAVE, t("Speichern", "Save"))).clicked() {
            ui.close();
            self.save(self.active, false);
        }
        if ui.button(il(IC_SAVE_AS, t("Speichern unter …", "Save as …"))).clicked() {
            ui.close();
            self.save(self.active, true);
        }
        if ui.button(il(IC_SAVE_ALL, t("Alle speichern", "Save all"))).clicked() {
            ui.close();
            self.save_all();
        }
        if ui.button(il(IC_PRINT, t("Drucken", "Print"))).clicked() {
            ui.close();
            self.print(&ctx);
        }
        ui.separator();
        if ui.button(il(IC_SEARCH, t("Suchen …", "Find …"))).clicked() {
            ui.close();
            self.open_find(false);
        }
        if ui.button(il(IC_REPLACE, t("Ersetzen …", "Replace …"))).clicked() {
            ui.close();
            self.open_find(true);
        }
        if ui.button(il(IC_GOTO, t("Gehe zu Zeile …", "Go to line …"))).clicked() {
            ui.close();
            self.goto = Some(String::new());
        }
        ui.separator();
        ui.checkbox(&mut self.s.wrap, t("Zeilenumbruch", "Word wrap"));
        ui.checkbox(&mut self.s.line_numbers, t("Zeilennummern", "Line numbers"));
        ui.menu_button(il(IC_LANG, t("Sprache", "Language")), |ui| {
            let cur = self.s.lang;
            let mut pick = None;
            if ui.radio(cur.is_none(), if cfg!(windows) { t("Wie Windows", "Same as Windows") } else { t("Wie System", "Same as system") }).clicked() {
                pick = Some(None);
            }
            if ui.radio(cur == Some(Lang::De), "Deutsch").clicked() {
                pick = Some(Some(Lang::De));
            }
            if ui.radio(cur == Some(Lang::En), "English").clicked() {
                pick = Some(Some(Lang::En));
            }
            if let Some(l) = pick {
                self.lang_switch(l);
                ui.close();
            }
        });
        ui.separator();
        let label = if self.is_default {
            il(IC_CHECK, t("SpeedyPad ist Standard-Editor", "SpeedyPad is the default editor"))
        } else {
            il(IC_STAR, t("Als Standard-Editor festlegen …", "Set as default editor …"))
        };
        let tip = if cfg!(windows) {
            t(
                "Öffnet die Windows-Einstellungen: dort SpeedyPad für .txt, .log, .csv, .xml usw. wählen",
                "Opens Windows Settings: choose SpeedyPad there for .txt, .log, .csv, .xml etc.",
            )
        } else {
            t("Öffnet .txt, .log, .csv, .xml, .json usw. künftig mit SpeedyPad", "Opens .txt, .log, .csv, .xml, .json etc. with SpeedyPad from now on")
        };
        // macOS: Standardprogramm wählt man im Finder („Informationen“ → „Öffnen mit“)
        if !cfg!(target_os = "macos") && ui.button(label).on_hover_text(tip).clicked() {
            ui.close();
            winsys::open_default_settings();
        }
        if ui.button(il(IC_INFO, t("Über SpeedyPad", "About SpeedyPad"))).clicked() {
            ui.close();
            self.about = true;
        }
    }

    // -----------------------------------------------------------------------
    // Tabs

    fn tab_bar(&mut self, ui: &mut Ui) {
        let mut switch = None;
        let mut close = None;
        let mut menu_action: Option<(usize, &'static str)> = None;
        let mut rects = Vec::with_capacity(self.tabs.len());
        let pointer = ui.ctx().pointer_interact_pos();
        let mut new_tab = false;
        egui::Panel::top("tabs")
            .show_separator_line(false)
            .frame(Frame::new().fill(CHROME).inner_margin(Margin { left: 8, right: 8, top: 0, bottom: 0 }))
            .show(ui, |ui| {
                let bar = ui.max_rect();
                ScrollArea::horizontal().id_salt("tab_scroll").auto_shrink([false, true]).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 2.0;
                        for i in 0..self.tabs.len() {
                            let (name, dirty, path) = {
                                let t = &self.tabs[i];
                                (t.name(), t.dirty, t.path.clone())
                            };
                            let active = i == self.active;
                            let fg = if active { INK } else { MUTED };
                            let mut x_rect = Rect::NOTHING;
                            let inner = Frame::new()
                                .fill(if active { Color32::WHITE } else { Color32::TRANSPARENT })
                                .corner_radius(CornerRadius { nw: 8, ne: 8, sw: 0, se: 0 })
                                .inner_margin(Margin { left: 12, right: 4, top: 6, bottom: 6 })
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 6.0;
                                        ui.label(RichText::new(IC_PAGE).family(icon_family()).size(13.0).color(if active { ACCENT_DARK } else { MUTED }));
                                        ui.scope(|ui| {
                                            ui.set_max_width(200.0);
                                            ui.add(egui::Label::new(RichText::new(&name).color(fg).size(13.0)).truncate().selectable(false));
                                        });
                                        if dirty {
                                            let (r, _) = ui.allocate_exact_size(vec2(8.0, 8.0), Sense::hover());
                                            ui.painter().circle_filled(r.center(), 3.5, ACCENT_DARK);
                                        }
                                        let x = Button::new(il_c(IC_CLOSE, "", fg)).frame(false).min_size(vec2(22.0, 22.0));
                                        let xr = ui.add(x).on_hover_text(tk("Tab schließen (Strg+W)", "Close tab (Ctrl+W)"));
                                        x_rect = xr.rect;
                                    });
                                });
                            let r = inner.response.rect;
                            rects.push(r);
                            if active {
                                ui.painter().line_segment([r.left_top() + vec2(6.0, 0.5), r.right_top() + vec2(-6.0, 0.5)], Stroke::new(2.5, ACCENT_LINE));
                            }
                            let resp = ui.interact(r, Id::unique(("tab", self.tabs[i].id)), Sense::click_and_drag());
                            if resp.clicked() {
                                let on_x = resp.interact_pointer_pos().is_some_and(|p| x_rect.expand(4.0).contains(p));
                                if on_x {
                                    close = Some(i);
                                } else {
                                    switch = Some(i);
                                }
                            }
                            if resp.drag_started() {
                                self.drag_tab = Some(i);
                                switch = Some(i);
                            }
                            if resp.middle_clicked() {
                                close = Some(i);
                            }
                            resp.context_menu(|ui| {
                                ui.set_min_width(220.0);
                                if ui.button(il(IC_CLOSE, t("Schließen", "Close"))).clicked() {
                                    menu_action = Some((i, "close"));
                                }
                                if ui.button(t("Andere schließen", "Close others")).clicked() {
                                    menu_action = Some((i, "others"));
                                }
                                if ui.button(t("Alle rechts davon schließen", "Close all to the right")).clicked() {
                                    menu_action = Some((i, "right"));
                                }
                                if path.is_some() {
                                    ui.separator();
                                    if ui.button(il(IC_COPY, t("Pfad kopieren", "Copy path"))).clicked() {
                                        menu_action = Some((i, "copy"));
                                    }
                                    if ui.button(il(IC_FOLDER, if cfg!(windows) {
                                        t("Im Explorer zeigen", "Show in Explorer")
                                    } else if cfg!(target_os = "macos") {
                                        t("Im Finder zeigen", "Show in Finder")
                                    } else {
                                        t("Im Ordner zeigen", "Show in folder")
                                    })).clicked() {
                                        menu_action = Some((i, "explorer"));
                                    }
                                    if ui.button(il(IC_RELOAD, t("Neu laden", "Reload"))).clicked() {
                                        menu_action = Some((i, "reload"));
                                    }
                                }
                            });
                            let tip = path.as_ref().map(|p| p.display().to_string()).unwrap_or_else(|| name.clone());
                            resp.on_hover_text(tip);
                        }
                        if ui.add(Button::new(il(IC_ADD, "")).frame(false).min_size(vec2(28.0, 28.0))).on_hover_text(tk("Neuer Tab (Strg+N)", "New tab (Ctrl+N)")).clicked() {
                            new_tab = true;
                        }
                        // Doppelklick auf freie Fläche: neuer Tab
                        let rest = ui.available_rect_before_wrap();
                        if rest.width() > 0.0 && ui.interact(rest, Id::unique("tab_rest"), Sense::click()).double_clicked() {
                            new_tab = true;
                        }
                    });
                });
                // Trennlinie unter den Tabs (der aktive Tab geht in die Fläche über)
                let y = bar.bottom() - 0.5;
                ui.painter().line_segment([pos2(bar.left() - 8.0, y), pos2(bar.right() + 8.0, y)], Stroke::new(1.0, LINE));
                if let Some(r) = rects.get(self.active) {
                    ui.painter().line_segment([pos2(r.left() + 1.0, y), pos2(r.right() - 1.0, y)], Stroke::new(1.0, Color32::WHITE));
                }
            });
        // Tabs per Ziehen umsortieren
        if let Some(from) = self.drag_tab {
            if ui.ctx().input(|i| i.pointer.any_down()) {
                if let Some(p) = pointer {
                    if let Some(to) = rects.iter().position(|r| p.x >= r.left() && p.x <= r.right()) {
                        if to != from {
                            self.move_tab(from, to);
                            self.drag_tab = Some(to);
                        }
                    }
                    ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
                }
            } else {
                self.drag_tab = None;
            }
        }
        self.tab_rects = rects;
        if new_tab {
            self.new_tab();
        }
        if let Some((i, what)) = menu_action {
            match what {
                "close" => self.close_tab(i),
                "others" => self.close_others(i, false),
                "right" => self.close_others(i, true),
                "copy" => {
                    if let Some(p) = &self.tabs[i].path {
                        ui.ctx().copy_text(p.display().to_string());
                    }
                }
                "explorer" => {
                    if let Some(p) = &self.tabs[i].path {
                        winsys::show_in_folder(p);
                    }
                }
                "reload" => {
                    if self.tabs[i].dirty {
                        self.switch_tab(i);
                        self.ask = Some(Ask::Reload(self.tabs[i].id));
                    } else {
                        self.reload(i, None);
                    }
                }
                _ => {}
            }
        } else if let Some(i) = close {
            self.close_tab(i);
        } else if let Some(i) = switch {
            self.switch_tab(i);
        }
    }

    // -----------------------------------------------------------------------
    // Suchleiste

    fn find_bar(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let count = self.match_count();
        egui::Panel::top("find")
            .frame(Frame::new().fill(Color32::WHITE).inner_margin(Margin { left: 12, right: 12, top: 6, bottom: 6 }).stroke(Stroke::new(1.0, LINE)))
            .show(ui, |ui| {
                let field_w = 260.0_f32.min(ui.available_width() * 0.35);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(IC_SEARCH).family(icon_family()).color(MUTED));
                    let r = ui.add(egui::TextEdit::singleline(&mut self.find.query).hint_text(t("Suchen", "Find")).desired_width(field_w).id(Id::unique("find_q")));
                    if self.find.focus {
                        r.request_focus();
                        // Suchbegriff markieren, damit Lostippen ihn ersetzt.
                        // Nicht innerhalb von ctx.memory_mut(): load/store sperren den Kontext selbst (Deadlock).
                        let mut st = egui::text_edit::TextEditState::load(&ctx, r.id).unwrap_or_default();
                        st.cursor.set_char_range(Some(CCursorRange::select_all_str(&self.find.query)));
                        st.store(&ctx, r.id);
                        self.find.focus = false;
                    }
                    if r.changed() {
                        self.find.message.clear();
                    }
                    if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                        let back = ui.input(|i| i.modifiers.shift);
                        self.find_next(!back, &ctx);
                        r.request_focus();
                    }
                    if ui.add(Button::new(il(IC_UP, "")).min_size(vec2(28.0, 26.0))).on_hover_text(tk("Vorheriger Treffer (Umschalt+F3)", "Previous match (Shift+F3)")).clicked() {
                        self.find_next(false, &ctx);
                    }
                    if ui.add(Button::new(il(IC_DOWN, "")).min_size(vec2(28.0, 26.0))).on_hover_text(t("Nächster Treffer (F3 / Enter)", "Next match (F3 / Enter)")).clicked() {
                        self.find_next(true, &ctx);
                    }
                    ui.add_space(6.0);
                    let toggle = |ui: &mut Ui, on: &mut bool, label: &str, tip: &str| {
                        let col = INK;
                        let b = Button::new(RichText::new(label).color(col).size(13.0).family(strong())).fill(if *on { ACCENT } else { SEGMENT }).min_size(vec2(30.0, 26.0));
                        if ui.add(b).on_hover_text(tip).clicked() {
                            *on = !*on;
                        }
                    };
                    toggle(ui, &mut self.s.match_case, "Aa", t("Groß-/Kleinschreibung beachten", "Match case"));
                    toggle(ui, &mut self.s.whole_word, "ab", t("Nur ganze Wörter", "Whole words only"));
                    toggle(ui, &mut self.s.regex, ".*", t("Regulärer Ausdruck", "Regular expression"));
                    ui.add_space(8.0);
                    let msg = if !self.find.message.is_empty() {
                        RichText::new(&self.find.message).color(if self.find.message.starts_with(t("Nicht", "Not")) { kind_color(Kind::Error) } else { MUTED })
                    } else {
                        match &count {
                            Ok(0) if !self.find.query.is_empty() => RichText::new(t("Keine Treffer", "No matches")).color(kind_color(Kind::Error)),
                            Ok(0) => RichText::new(""),
                            Ok(1) => RichText::new(t("1 Treffer", "1 match")).color(MUTED),
                            Ok(n) => RichText::new(format!("{n} {}", t("Treffer", "matches"))).color(MUTED),
                            Err(e) => RichText::new(e).color(kind_color(Kind::Error)),
                        }
                    };
                    ui.label(msg.size(12.5));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.add(Button::new(il(IC_CLOSE, "")).frame(false).min_size(vec2(26.0, 26.0))).on_hover_text(t("Schließen (Esc)", "Close (Esc)")).clicked() {
                            self.find.open = false;
                            self.tabs[self.active].hit = None;
                            self.tabs[self.active].focus = true;
                        }
                    });
                });
                if self.find.replace {
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(IC_REPLACE).family(icon_family()).color(MUTED));
                        let r = ui.add(egui::TextEdit::singleline(&mut self.find.replacement).hint_text(t("Ersetzen durch", "Replace with")).desired_width(field_w));
                        if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                            self.replace_one(&ctx);
                            r.request_focus();
                        }
                        if ui.add(secondary(t("Ersetzen", "Replace")).min_size(vec2(0.0, 26.0))).on_hover_text(t("Treffer ersetzen und weitersuchen", "Replace match and find next")).clicked() {
                            self.replace_one(&ctx);
                        }
                        if ui.add(secondary(t("Alle ersetzen", "Replace all")).min_size(vec2(0.0, 26.0))).clicked() {
                            self.replace_all(&ctx);
                        }
                        if self.s.regex {
                            ui.label(RichText::new(t("$1, $2 … = Gruppen", "$1, $2 … = groups")).color(MUTED).size(12.0));
                        }
                    });
                }
            });
    }

    fn conflict_bar(&mut self, ui: &mut Ui) {
        let i = self.active;
        let Some(c) = self.tabs[i].conflict else { return };
        let mut action = None;
        egui::Panel::top("conflict").frame(Frame::new().fill(WARN_SOFT).inner_margin(Margin::symmetric(12, 6))).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(IC_WARN).family(icon_family()).color(kind_color(Kind::Warning)));
                let msg = match c {
                    Conflict::Changed => t(
                        "Die Datei wurde außerhalb von SpeedyPad geändert. Hier gibt es aber ungespeicherte Änderungen.",
                        "The file was changed outside SpeedyPad, but there are unsaved changes here.",
                    ),
                    Conflict::Deleted => t("Die Datei existiert nicht mehr. Speichern legt sie neu an.", "The file no longer exists. Saving creates it again."),
                };
                ui.label(RichText::new(msg).color(INK));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.add(secondary(t("Behalten", "Keep")).min_size(vec2(0.0, 26.0))).clicked() {
                        action = Some(false);
                    }
                    if c == Conflict::Changed && ui.add(secondary(t("Neu laden", "Reload")).min_size(vec2(0.0, 26.0))).clicked() {
                        action = Some(true);
                    }
                });
            });
        });
        match action {
            Some(true) => self.reload(i, None),
            Some(false) => {
                let tab = &mut self.tabs[i];
                tab.conflict = None;
                tab.disk = tab.path.as_deref().and_then(disk_stamp);
                if tab.disk.is_none() {
                    tab.saved_hash = 0; // gilt als geändert, bis gespeichert
                    tab.changed();
                }
            }
            None => {}
        }
    }

    // -----------------------------------------------------------------------
    // Statusleiste

    fn status_bar(&mut self, ui: &mut Ui) {
        egui::Panel::bottom("status").frame(Frame::new().fill(CHROME).inner_margin(Margin::symmetric(10, 2))).show(ui, |ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                // Zoom
                if ui.add(Button::new(il(IC_ZOOM_IN, "")).frame(false).min_size(vec2(24.0, 22.0))).on_hover_text(tk("Größer (Strg++)", "Larger (Ctrl++)")).clicked() {
                    self.s.font_size = (self.s.font_size + 1.0).min(72.0);
                }
                let pct = (self.s.font_size / 14.0 * 100.0).round();
                if ui.add(Button::new(RichText::new(format!("{pct} %")).size(12.0).color(MUTED)).frame(false).min_size(vec2(44.0, 22.0)))
                    .on_hover_text(tk("Schriftgröße – Klick setzt auf 100 % (Strg+0)", "Font size – click resets to 100% (Ctrl+0)"))
                    .clicked()
                {
                    self.s.font_size = 14.0;
                }
                if ui.add(Button::new(il(IC_ZOOM_OUT, "")).frame(false).min_size(vec2(24.0, 22.0))).on_hover_text(tk("Kleiner (Strg+-)", "Smaller (Ctrl+-)")).clicked() {
                    self.s.font_size = (self.s.font_size - 1.0).max(6.0);
                }
                vsep(ui);
                let i = self.active;
                // Zeilenende
                let eol = self.tabs[i].eol;
                ui.menu_button(RichText::new(eol.short()).size(12.0).color(INK), |ui| {
                    ui.label(RichText::new(t("Zeilenende beim Speichern", "Line ending when saving")).color(MUTED).size(12.0));
                    for e in Eol::ALL {
                        if ui.radio(eol == e, e.label()).clicked() {
                            let tab = &mut self.tabs[i];
                            if tab.eol != e {
                                tab.eol = e;
                                tab.saved_hash = 0;
                                tab.changed();
                            }
                            ui.close();
                        }
                    }
                })
                .response
                .on_hover_text(t("Zeilenende", "Line ending"));
                // Kodierung
                let enc = self.tabs[i].enc;
                let has_path = self.tabs[i].path.is_some();
                let dirty = self.tabs[i].dirty;
                ui.menu_button(RichText::new(enc.short()).size(12.0).color(INK), |ui| {
                    ui.set_min_width(230.0);
                    ui.label(RichText::new(t("Speichern als", "Save as")).color(MUTED).size(12.0));
                    for e in Encoding::ALL {
                        if ui.radio(enc == e, e.label()).clicked() {
                            let tab = &mut self.tabs[i];
                            if tab.enc != e {
                                tab.enc = e;
                                tab.saved_hash = 0;
                                tab.changed();
                            }
                            ui.close();
                        }
                    }
                    if has_path {
                        ui.separator();
                        ui.label(RichText::new(t("Datei neu laden als", "Reopen file as")).color(MUTED).size(12.0));
                        ui.add_enabled_ui(!dirty, |ui| {
                            for e in [Encoding::Utf8, Encoding::Ansi, Encoding::Utf16Le] {
                                if ui.button(e.label()).clicked() {
                                    self.reload(i, Some(e));
                                    ui.close();
                                }
                            }
                        });
                    }
                })
                .response
                .on_hover_text(t("Zeichenkodierung", "Character encoding"));
                // Sprache
                let lang = self.tabs[i].syntax;
                ui.menu_button(RichText::new(lang.short(de())).size(12.0).color(INK), |ui| {
                    ui.set_min_width(240.0);
                    for l in syntax::Lang::ALL {
                        if ui.radio(lang == l, l.name(de())).clicked() {
                            let tab = &mut self.tabs[i];
                            tab.syntax = l;
                            tab.syntax_manual = true;
                            self.session_dirty = true;
                            ui.close();
                        }
                    }
                })
                .response
                .on_hover_text(t("Hervorhebung", "Highlighting"));
                vsep(ui);
                let tab = &mut self.tabs[i];
                let (line, col) = tab.line_col();
                let lines = tab.line_count();
                let sel = tab.cursor.0.abs_diff(tab.cursor.1);
                let mut pos = format!("{} {line}, {} {col}", t("Z", "Ln"), t("Sp", "Col"));
                if sel > 0 {
                    pos.push_str(&format!("  ({sel} {})", t("ausgewählt", "selected")));
                }
                ui.label(RichText::new(pos).size(12.0).color(INK)).on_hover_text(format!("{lines} {}", t("Zeilen", "lines")));
                // Links: Pfad und Meldungen
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    let tab = &self.tabs[i];
                    let text = if !self.status.is_empty() {
                        RichText::new(&self.status).color(ACCENT_DARK)
                    } else {
                        match &tab.path {
                            Some(p) => RichText::new(p.display().to_string()).color(MUTED),
                            None => RichText::new(t("Noch nicht gespeichert", "Not saved yet")).color(MUTED),
                        }
                    };
                    ui.add(egui::Label::new(text.size(12.0)).truncate());
                    if tab.text.len() > MAX_HIGHLIGHT && tab.syntax != syntax::Lang::Text {
                        ui.label(RichText::new(t("· große Datei: ohne Hervorhebung", "· large file: no highlighting")).color(MUTED).size(12.0));
                    }
                });
            });
        });
    }

    // -----------------------------------------------------------------------
    // Editor

    fn editor(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let size = self.s.font_size;
        let wrap = self.s.wrap;
        let show_numbers = self.s.line_numbers;
        let modal = self.ask.is_some() || self.ansi_problem.is_some() || self.error.is_some() || self.goto.is_some() || self.about;
        let full = ui.max_rect();
        // Strg+Mausrad: Schriftgröße
        if ui.rect_contains_pointer(full) {
            let z = ctx.input(|i| i.zoom_delta());
            if z != 1.0 {
                self.s.font_size = (self.s.font_size * z).clamp(6.0, 72.0);
            }
        }
        let tab = &mut self.tabs[self.active];
        let id = tab.editor_id();
        let lines = tab.line_count();
        let digits = lines.to_string().len().max(3) as f32;
        let char_w = ctx.fonts_mut(|f| f.glyph_width(&FontId::monospace(size), '0'));
        let gutter_w = if show_numbers { (digits * char_w + 22.0).round() } else { 6.0 };
        let gutter = Rect::from_min_max(full.min, pos2(full.min.x + gutter_w, full.max.y));
        let area = Rect::from_min_max(pos2(gutter.max.x, full.min.y), full.max);

        if let Some((a, b)) = tab.pending_sel.take() {
            let mut st = TextEditState::load(&ctx, id).unwrap_or_default();
            st.cursor.set_char_range(Some(CCursorRange::two(CCursor::new(b), CCursor::new(a))));
            st.store(&ctx, id);
            tab.cursor = (a, b);
        }
        if tab.focus && !modal && !self.find.focus {
            let others_focused = ctx.memory(|m| m.focused().is_some_and(|f| f != id));
            if !others_focused || !self.find.open {
                ctx.memory_mut(|m| m.request_focus(id));
            }
            tab.focus = false;
        }

        let Tab { text, layout, syntax: lang, hit, scroll_to_cursor, .. } = tab;
        let lang = *lang;
        let mut layouter = |ui: &Ui, buf: &dyn egui::TextBuffer, wrap_width: f32| -> Arc<egui::Galley> {
            let s = buf.as_str();
            let ww = if wrap { wrap_width } else { f32::INFINITY };
            if let Some(c) = layout.as_ref() {
                if c.lang == lang && c.size == size && c.wrap == ww && c.text == s {
                    return c.galley.clone();
                }
            }
            let galley = ui.fonts_mut(|f| f.layout_job(build_job(s, lang, size, ww)));
            *layout = Some(LayoutCache { text: s.to_string(), lang, size, wrap: ww, galley: galley.clone() });
            galley
        };

        let mut ui_area = ui.new_child(egui::UiBuilder::new().max_rect(area).layout(Layout::top_down(Align::Min)));
        let bg_slot = ui_area.painter().add(egui::Shape::Noop);
        let scroll = if wrap { ScrollArea::vertical() } else { ScrollArea::both() };
        let out = scroll.id_salt(("editor_scroll", id)).auto_shrink([false, false]).show(&mut ui_area, |ui| {
            let w = if wrap { ui.available_width() } else { f32::INFINITY };
            let h = ui.available_height();
            let te = egui::TextEdit::multiline(text)
                .id(id)
                .font(FontId::monospace(size))
                .frame(Frame::NONE)
                .margin(Margin { left: 6, right: 12, top: 6, bottom: 6 })
                .desired_width(w)
                .min_size(vec2(ui.available_width(), h))
                .lock_focus(true)
                .interactive(!modal)
                .layouter(&mut layouter);
            let out = te.show(ui);
            if *scroll_to_cursor {
                *scroll_to_cursor = false;
                // Nicht out.cursor_range: das ist None, solange der Fokus im Suchfeld liegt.
                if let Some(r) = out.state.cursor.char_range() {
                    let rect = out.galley.pos_from_cursor(r.primary).translate(out.galley_pos.to_vec2());
                    ui.scroll_to_rect(rect.expand2(vec2(40.0, 30.0)), Some(Align::Center));
                }
            }
            out
        });
        let out = out.inner;
        let changed = out.response.changed();
        let galley = out.galley.clone();
        let gpos = out.galley_pos;
        let clip = out.text_clip_rect.intersect(area);

        // Aktuelle Zeile und Suchtreffer hinter dem Text
        let mut bg = vec![];
        let cursor = out.cursor_range.map(|r| (r.primary.index.0, r.secondary.index.0));
        let cur_row_y = cursor.map(|(p, _)| galley.pos_from_cursor(CCursor::new(p)).translate(gpos.to_vec2()));
        if let Some(r) = cur_row_y {
            let row = Rect::from_min_max(pos2(area.left(), r.min.y), pos2(area.right(), r.max.y));
            bg.push(egui::Shape::rect_filled(row, 0.0, CURRENT_LINE));
        }
        if let Some((a, b)) = *hit {
            for r in range_rects(&galley, a, b) {
                bg.push(egui::Shape::rect_filled(r.translate(gpos.to_vec2()).expand2(vec2(1.0, 0.0)), 2.0, HIT));
            }
        }
        ui_area.painter().set(bg_slot, egui::Shape::Vec(bg));

        // Zeilennummern
        let p = ui.painter_at(gutter);
        p.rect_filled(gutter, 0.0, Color32::WHITE);
        if show_numbers {
            let font = FontId::monospace(size * 0.86);
            let cur_line = cur_row_y.map(|r| r.center().y);
            let mut line = 1usize;
            let mut new_para = true;
            for row in &galley.rows {
                let y0 = gpos.y + row.pos.y;
                let y1 = y0 + row.row.size.y;
                if new_para && y1 >= clip.top() - 2.0 && y0 <= clip.bottom() + 2.0 {
                    let is_cur = cur_line.is_some_and(|cy| cy >= y0 && cy < y1);
                    let col = if is_cur { ACCENT_DARK } else { GUTTER };
                    p.text(pos2(gutter.right() - 12.0, (y0 + y1) / 2.0), Align2::RIGHT_CENTER, line.to_string(), font.clone(), col);
                }
                if y0 > clip.bottom() {
                    break;
                }
                new_para = row.ends_with_newline;
                if row.ends_with_newline {
                    line += 1;
                }
            }
            p.line_segment([pos2(gutter.right() - 4.0, gutter.top()), pos2(gutter.right() - 4.0, gutter.bottom())], Stroke::new(1.0, Color32::from_rgb(238, 240, 243)));
        }

        let tab = &mut self.tabs[self.active];
        if let Some(c) = cursor {
            if c != tab.cursor {
                tab.cursor = c;
                self.session_dirty = true;
                if tab.hit.is_some_and(|(a, b)| (c.0.min(c.1), c.0.max(c.1)) != (a, b)) {
                    tab.hit = None;
                }
            }
        }
        if changed {
            tab.changed();
        }
    }

    // -----------------------------------------------------------------------
    // Dialoge

    fn dialogs(&mut self, ctx: &egui::Context) {
        let modal = |id: &str| egui::Modal::new(Id::unique(id));

        if let Some(e) = self.error.clone() {
            modal("error").show(ctx, |ui| {
                ui.set_max_width(460.0);
                ui.label(heading("SpeedyPad"));
                ui.add_space(6.0);
                ui.label(RichText::new(e).color(INK));
                ui.add_space(10.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.add(primary("OK")).clicked() || ui.input(|i| i.key_pressed(Key::Enter) || i.key_pressed(Key::Escape)) {
                        self.error = None;
                    }
                });
            });
        }

        if let Some(ask) = self.ask {
            let id = match ask {
                Ask::CloseTab(id) | Ask::Reload(id) => id,
            };
            let Some(i) = self.index_of(id) else {
                self.ask = None;
                return;
            };
            let name = self.tabs[i].name();
            let mut choice = None;
            modal("ask").show(ctx, |ui| {
                ui.set_width(420.0);
                ui.label(heading(match ask {
                    Ask::CloseTab(_) => t("Änderungen speichern?", "Save changes?"),
                    Ask::Reload(_) => t("Neu laden?", "Reload?"),
                }));
                ui.add_space(6.0);
                let msg = match ask {
                    Ask::CloseTab(_) => format!("«{name}» {}", t("wurde geändert. Vor dem Schließen speichern?", "has changed. Save before closing?")),
                    Ask::Reload(_) => format!("«{name}» {}", t("hat ungespeicherte Änderungen. Diese gehen beim Neu laden verloren.", "has unsaved changes. They will be lost when reloading.")),
                };
                ui.label(RichText::new(msg).color(INK));
                ui.add_space(12.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.add(secondary(t("Abbrechen", "Cancel"))).clicked() || ui.input(|i| i.key_pressed(Key::Escape)) {
                        choice = Some(0);
                    }
                    match ask {
                        Ask::CloseTab(_) => {
                            if ui.add(secondary(t("Nicht speichern", "Don't save"))).clicked() {
                                choice = Some(2);
                            }
                            if ui.add(primary(t("Speichern", "Save"))).clicked() || ui.input(|i| i.key_pressed(Key::Enter)) {
                                choice = Some(1);
                            }
                        }
                        Ask::Reload(_) => {
                            if ui.add(primary(t("Neu laden", "Reload"))).clicked() {
                                choice = Some(2);
                            }
                        }
                    }
                });
            });
            match (choice, ask) {
                (Some(0), _) => self.ask = None,
                (Some(1), Ask::CloseTab(_)) => {
                    self.ask = None;
                    if self.save(i, false) {
                        self.remove_tab(i);
                    }
                }
                (Some(2), Ask::CloseTab(_)) => {
                    self.ask = None;
                    self.remove_tab(i);
                }
                (Some(2), Ask::Reload(_)) => {
                    self.ask = None;
                    self.reload(i, None);
                }
                _ => {}
            }
        }

        if let Some((id, missing)) = self.ansi_problem.clone() {
            let mut choice = None;
            modal("ansi").show(ctx, |ui| {
                ui.set_width(440.0);
                ui.label(heading(t("Zeichen passen nicht in ANSI", "Characters don't fit into ANSI")));
                ui.add_space(6.0);
                ui.label(
                    RichText::new(format!(
                        "{}\n\n{missing}",
                        t(
                            "Diese Zeichen lassen sich in der Kodierung ANSI (Windows-1252) nicht speichern:",
                            "These characters cannot be saved in the ANSI (Windows-1252) encoding:"
                        )
                    ))
                    .color(INK),
                );
                ui.add_space(12.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.add(secondary(t("Abbrechen", "Cancel"))).clicked() || ui.input(|i| i.key_pressed(Key::Escape)) {
                        choice = Some(false);
                    }
                    if ui.add(primary(t("Als UTF-8 speichern", "Save as UTF-8"))).clicked() {
                        choice = Some(true);
                    }
                });
            });
            if let Some(c) = choice {
                self.ansi_problem = None;
                if let (true, Some(i)) = (c, self.index_of(id)) {
                    self.tabs[i].enc = Encoding::Utf8;
                    self.save(i, false);
                }
            }
        }

        if let Some(mut g) = self.goto.clone() {
            let lines = self.tabs[self.active].line_count();
            let mut done = None;
            modal("goto").show(ctx, |ui| {
                ui.set_width(300.0);
                ui.label(heading(t("Gehe zu Zeile", "Go to line")));
                ui.add_space(6.0);
                let r = ui.add(egui::TextEdit::singleline(&mut g).hint_text(format!("1 – {lines}")).desired_width(f32::INFINITY));
                r.request_focus();
                ui.add_space(10.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.add(primary("OK")).clicked() || ui.input(|i| i.key_pressed(Key::Enter)) {
                        done = Some(true);
                    }
                    if ui.add(secondary(t("Abbrechen", "Cancel"))).clicked() || ui.input(|i| i.key_pressed(Key::Escape)) {
                        done = Some(false);
                    }
                });
            });
            match done {
                Some(true) => {
                    self.goto = None;
                    if let Ok(n) = g.trim().parse::<usize>() {
                        self.goto_line(n.clamp(1, lines));
                    }
                }
                Some(false) => self.goto = None,
                None => self.goto = Some(g.chars().filter(|c| c.is_ascii_digit()).collect()),
            }
        }

        if self.about {
            modal("about").show(ctx, |ui| {
                ui.set_width(400.0);
                ui.vertical_centered(|ui| {
                    if let Some(tex) = &self.logo {
                        ui.add(egui::Image::new(tex).fit_to_exact_size(vec2(72.0, 72.0)));
                    }
                    ui.label(heading(&format!("SpeedyPad {}", env!("CARGO_PKG_VERSION"))).size(19.0));
                    ui.label(RichText::new(t("Schneller, schlanker Texteditor", "Fast, lean text editor")).color(MUTED));
                });
                ui.add_space(12.0);
                let rows: [(&str, &str, &str); 10] = [
                    ("Strg+N / O / S", "Neu / Öffnen / Speichern", "New / Open / Save"),
                    ("Strg+Umschalt+S", "Speichern unter", "Save as"),
                    ("Strg+W / Strg+Tab", "Tab schließen / wechseln", "Close / switch tab"),
                    ("Strg+Umschalt+T", "Geschlossenen Tab wieder öffnen", "Reopen closed tab"),
                    ("Strg+F / H / G", "Suchen / Ersetzen / Gehe zu Zeile", "Find / Replace / Go to line"),
                    ("F3 / Umschalt+F3", "Weitersuchen / zurück", "Find next / previous"),
                    ("Strg+D", "Zeile duplizieren", "Duplicate line"),
                    ("Strg+Z / Y", "Rückgängig / Wiederholen", "Undo / Redo"),
                    ("Alt+Z", "Zeilenumbruch", "Word wrap"),
                    ("Strg+Mausrad", "Schriftgröße", "Font size"),
                ];
                egui::Grid::new("keys").num_columns(2).spacing(vec2(18.0, 5.0)).show(ui, |ui| {
                    for (k, d, e) in rows {
                        let k = if de() { k.to_string() } else { k.replace("Strg", "Ctrl").replace("Umschalt", "Shift").replace("Mausrad", "wheel") };
                        let k = mac_keys(&k);
                        ui.label(RichText::new(k).color(INK).family(strong()).size(12.5));
                        ui.label(RichText::new(t(d, e)).color(MUTED).size(12.5));
                        ui.end_row();
                    }
                });
                ui.add_space(10.0);
                ui.label(
                    RichText::new(t(
                        "Offene Tabs – auch ungespeicherte – sind beim nächsten Start wieder da.",
                        "Open tabs – even unsaved ones – are back on the next start.",
                    ))
                    .color(MUTED)
                    .size(12.0),
                );
                ui.add_space(8.0);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.add(primary(t("Schließen", "Close"))).clicked() || ui.input(|i| i.key_pressed(Key::Escape)) {
                        self.about = false;
                    }
                    ui.hyperlink_to("speedypad.sabineundmarc.ch", "https://speedypad.sabineundmarc.ch");
                });
            });
        }
        let _ = (StrokeKind::Inside, IC_NUMBERS);
    }
}
