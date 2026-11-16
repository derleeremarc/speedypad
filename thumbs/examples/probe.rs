//! Test: Vorschaubilder der Demo-Dateien als PNG schreiben.
//!   cargo run --example probe -- <ausgabeordner>
fn main() {
    let out = std::path::PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| ".".into()));
    let demo = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets/demo");
    for e in std::fs::read_dir(demo).unwrap().flatten() {
        let p = e.path();
        let bytes = std::fs::read(&p).unwrap();
        let ext = p.extension().map(|e| e.to_string_lossy().to_string()).unwrap_or_default();
        for cx in [96u32, 256] {
            let (bgra, w, h) = speedypad_thumbs::render::render(&bytes, &ext, cx).expect("render");
            let mut rgba = bgra.clone();
            for px in rgba.chunks_exact_mut(4) {
                px.swap(0, 2);
                px[3] = 255;
            }
            let name = format!("{}-{cx}.png", p.file_name().unwrap().to_string_lossy());
            image::save_buffer(out.join(name), &rgba, w as u32, h as u32, image::ColorType::Rgba8).unwrap();
        }
    }
    println!("ok");
}
