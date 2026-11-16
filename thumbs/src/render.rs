//! Vorschaubild einer Textdatei: weißes Blatt mit den ersten Zeilen in Syntaxfarben.

use crate::syntax::{self, Kind};
use crate::textfile;
use ab_glyph::{Font, FontVec, PxScale, ScaleFont};
use std::sync::OnceLock;

/// Festbreitenschrift aus dem Windows-Schriftordner (einmal pro Prozess).
fn font() -> Option<&'static FontVec> {
    static F: OnceLock<Option<FontVec>> = OnceLock::new();
    F.get_or_init(|| {
        let windir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
        let dir = std::path::Path::new(&windir).join("Fonts");
        ["CascadiaMono.ttf", "consola.ttf", "cour.ttf"]
            .iter()
            .find_map(|n| std::fs::read(dir.join(n)).ok().and_then(|b| FontVec::try_from_vec(b).ok()))
    })
    .as_ref()
}

fn color(k: Kind) -> [u8; 3] {
    match k {
        Kind::Normal => [35, 38, 43],
        Kind::Comment => [56, 142, 60],
        Kind::String | Kind::Code => [163, 21, 21],
        Kind::Keyword | Kind::Tag | Kind::Emphasis => [0, 51, 179],
        Kind::Number | Kind::Entity => [176, 90, 0],
        Kind::Attr | Kind::Variable | Kind::Key => [135, 16, 148],
        Kind::Punct => [107, 112, 121],
        Kind::Label | Kind::Heading | Kind::Info => [2, 119, 189],
        Kind::Error => [198, 40, 40],
        Kind::Warning => [230, 81, 0],
        Kind::Muted => [140, 145, 153],
        Kind::Column(c) => {
            const C: [[u8; 3]; 8] =
                [[21, 101, 192], [198, 40, 40], [46, 125, 50], [106, 27, 154], [239, 108, 0], [0, 131, 143], [173, 20, 87], [93, 64, 55]];
            C[c as usize % 8]
        }
    }
}

/// Rendert die Vorschau so, dass die längere Seite `cx` Pixel hat. Ergebnis: BGRA (deckend), Breite, Höhe.
pub fn render(bytes: &[u8], ext: &str, cx: u32) -> Option<(Vec<u8>, i32, i32)> {
    let cx = cx.clamp(16, 1024) as i32;
    let (h, w) = (cx, (cx as f32 * 0.78).round() as i32);
    let mut px = vec![255u8; (w * h * 4) as usize];
    let put = |px: &mut [u8], x: i32, y: i32, c: [u8; 3], a: f32| {
        if x < 0 || y < 0 || x >= w || y >= h || a <= 0.0 {
            return;
        }
        let i = ((y * w + x) * 4) as usize;
        let a = a.min(1.0);
        for (k, ch) in [c[2], c[1], c[0]].into_iter().enumerate() {
            px[i + k] = (px[i + k] as f32 * (1.0 - a) + ch as f32 * a).round() as u8;
        }
    };
    // Rand
    let border = [200, 204, 210];
    for x in 0..w {
        put(&mut px, x, 0, border, 1.0);
        put(&mut px, x, h - 1, border, 1.0);
    }
    for y in 0..h {
        put(&mut px, 0, y, border, 1.0);
        put(&mut px, w - 1, y, border, 1.0);
    }

    // Text: nur die ersten Zeilen
    let (text, _, _) = textfile::decode(bytes);
    let lines_max = 26usize;
    let mut cut = text.len();
    let mut n = 0;
    for (i, c) in text.char_indices() {
        if c == '\n' {
            n += 1;
            if n >= lines_max {
                cut = i;
                break;
            }
        }
    }
    let text = text[..cut].replace('\t', "    ");
    let lang = match syntax::Lang::from_ext(ext) {
        syntax::Lang::Text => syntax::Lang::sniff(&text),
        l => l,
    };
    let spans = syntax::highlight(&text, lang);
    let mut kinds = vec![Kind::Normal; text.len()];
    for (a, b, k) in spans {
        for x in kinds.iter_mut().take(b).skip(a) {
            *x = k;
        }
    }

    let font = font()?;
    let margin = (cx as f32 * 0.07).max(2.0);
    let line_h = (h as f32 - 2.0 * margin) / lines_max as f32;
    let scale = PxScale::from(line_h * 0.92);
    let sf = font.as_scaled(scale);
    let right = w as f32 - margin * 0.6;
    let mut y = margin + sf.ascent();
    let mut x = margin;
    for (bi, ch) in text.char_indices() {
        if ch == '\n' {
            y += line_h;
            x = margin;
            continue;
        }
        if y - sf.ascent() > h as f32 - margin {
            break;
        }
        let id = font.glyph_id(ch);
        let adv = sf.h_advance(id);
        if x + adv * 0.5 > right || ch.is_whitespace() {
            x += adv;
            continue;
        }
        let c = color(kinds.get(bi).copied().unwrap_or(Kind::Normal));
        let g = id.with_scale_and_position(scale, ab_glyph::point(x, y));
        if let Some(og) = font.outline_glyph(g) {
            let bb = og.px_bounds();
            og.draw(|gx, gy, a| {
                let px_x = bb.min.x as i32 + gx as i32;
                if (px_x as f32) < right {
                    put(&mut px, px_x, bb.min.y as i32 + gy as i32, c, a);
                }
            });
        }
        x += adv;
    }
    Some((px, w, h))
}
