//! Syntax-Hervorhebung: zerlegt Text in farbige Abschnitte.
//!
//! Bewusst einfach (zeilenbasiert mit wenigen mehrzeiligen Zuständen) und schnell.
//! Wird auch von der Vorschaubild-DLL (thumbs/) eingebunden – daher nur `std`.

#![allow(dead_code)]

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, Default, serde::Serialize, serde::Deserialize)]
pub enum Lang {
    #[default]
    Text,
    Batch,
    Csv,
    Ini,
    Json,
    Log,
    Markdown,
    PowerShell,
    Python,
    Shell,
    Sql,
    Xml,
    Html,
    Yaml,
    CLike,
    Css,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Kind {
    Normal,
    Comment,
    String,
    Keyword,
    Number,
    Tag,
    Attr,
    Punct,
    Variable,
    Label,
    Key,
    Entity,
    Heading,
    Emphasis,
    Code,
    Error,
    Warning,
    Info,
    Muted,
    /// CSV-Spalte (Farbe nach Spaltennummer)
    Column(u8),
}

/// Abschnitt: Byte-Bereich und Art.
pub type Span = (usize, usize, Kind);

impl Lang {
    pub const ALL: [Lang; 16] = [
        Lang::Text,
        Lang::Batch,
        Lang::CLike,
        Lang::Css,
        Lang::Csv,
        Lang::Html,
        Lang::Ini,
        Lang::Json,
        Lang::Log,
        Lang::Markdown,
        Lang::PowerShell,
        Lang::Python,
        Lang::Shell,
        Lang::Sql,
        Lang::Xml,
        Lang::Yaml,
    ];

    pub fn name(self, de: bool) -> &'static str {
        match self {
            Lang::Text => {
                if de {
                    "Normaler Text"
                } else {
                    "Plain text"
                }
            }
            Lang::Batch => "Batch (.bat, .cmd)",
            Lang::Csv => "CSV",
            Lang::Ini => "INI / Registry",
            Lang::Json => "JSON",
            Lang::Log => "Log",
            Lang::Markdown => "Markdown",
            Lang::PowerShell => "PowerShell",
            Lang::Python => "Python",
            Lang::Shell => "Shell (sh, bash)",
            Lang::Sql => "SQL",
            Lang::Xml => "XML",
            Lang::Html => "HTML",
            Lang::Yaml => "YAML",
            Lang::CLike => "C / C# / Java / JavaScript / Rust",
            Lang::Css => "CSS",
        }
    }

    pub fn short(self, de: bool) -> &'static str {
        match self {
            Lang::Text => {
                if de {
                    "Text"
                } else {
                    "Text"
                }
            }
            Lang::Batch => "Batch",
            Lang::CLike => "Code",
            Lang::Ini => "INI",
            Lang::Shell => "Shell",
            l => l.name(de),
        }
    }

    pub fn from_ext(ext: &str) -> Lang {
        match ext.to_ascii_lowercase().as_str() {
            "bat" | "cmd" | "nt" => Lang::Batch,
            "csv" | "tsv" | "tab" => Lang::Csv,
            "ini" | "cfg" | "inf" | "reg" | "conf" | "properties" | "toml" | "editorconfig" | "gitconfig" | "url" | "desktop" => Lang::Ini,
            "json" | "jsonc" | "json5" | "geojson" | "webmanifest" | "ipynb" => Lang::Json,
            "log" | "out" | "err" => Lang::Log,
            "md" | "markdown" | "mdown" => Lang::Markdown,
            "ps1" | "psm1" | "psd1" => Lang::PowerShell,
            "py" | "pyw" => Lang::Python,
            "sh" | "bash" | "zsh" => Lang::Shell,
            "sql" => Lang::Sql,
            "xml" | "xsd" | "xsl" | "xslt" | "svg" | "xaml" | "config" | "csproj" | "vbproj" | "vcxproj" | "props" | "targets" | "resx"
            | "manifest" | "plist" | "kml" | "gpx" | "rss" | "atom" | "nuspec" | "wsdl" | "xlf" | "pom" | "fxml" => Lang::Xml,
            "html" | "htm" | "xhtml" | "php" | "vue" => Lang::Html,
            "yml" | "yaml" => Lang::Yaml,
            "c" | "h" | "cpp" | "cc" | "cxx" | "hpp" | "hh" | "cs" | "java" | "js" | "mjs" | "cjs" | "ts" | "tsx" | "jsx" | "rs" | "go" | "kt"
            | "kts" | "swift" | "dart" | "scala" | "groovy" | "gradle" | "php3" | "m" => Lang::CLike,
            "css" | "scss" | "less" => Lang::Css,
            _ => Lang::Text,
        }
    }

    pub fn from_path(p: &std::path::Path) -> Lang {
        let name = p.file_name().map(|s| s.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
        match name.as_str() {
            "dockerfile" | "makefile" | ".bashrc" | ".profile" => return Lang::Shell,
            ".gitignore" | ".gitattributes" | ".dockerignore" => return Lang::Shell,
            ".editorconfig" | ".gitconfig" => return Lang::Ini,
            _ => {}
        }
        p.extension().map(|e| Lang::from_ext(&e.to_string_lossy())).unwrap_or(Lang::Text)
    }

    /// Sprache am Inhalt erkennen, wenn die Dateiendung nichts sagt.
    pub fn sniff(text: &str) -> Lang {
        let t = text.trim_start_matches('\u{feff}').trim_start();
        if t.starts_with("<?xml") {
            return Lang::Xml;
        }
        let lower: String = t.chars().take(15).collect::<String>().to_ascii_lowercase();
        if lower.starts_with("<!doctype html") || lower.starts_with("<html") {
            return Lang::Html;
        }
        if lower.starts_with("@echo off") {
            return Lang::Batch;
        }
        if t.starts_with("#!") {
            let first = t.lines().next().unwrap_or("");
            if first.contains("python") {
                return Lang::Python;
            }
            return Lang::Shell;
        }
        if (t.starts_with('{') || t.starts_with('[')) && serde_like_json(t) {
            return Lang::Json;
        }
        Lang::Text
    }
}

fn serde_like_json(t: &str) -> bool {
    let first = t.lines().next().unwrap_or("").trim();
    first == "{" || first == "[" || first.starts_with("{\"") || first.starts_with("[{") || first.starts_with("[\"")
}

/// Zerlegt `text` in Abschnitte. Lücken zwischen Abschnitten sind `Kind::Normal`.
pub fn highlight(text: &str, lang: Lang) -> Vec<Span> {
    let mut out = Vec::new();
    match lang {
        Lang::Text => {}
        Lang::Xml | Lang::Html => xml(text, &mut out),
        Lang::Batch => line_based(text, &mut out, batch_line),
        Lang::Csv => csv(text, &mut out),
        Lang::Ini => line_based(text, &mut out, ini_line),
        Lang::Log => line_based(text, &mut out, log_line),
        Lang::Markdown => markdown(text, &mut out),
        Lang::Json => code(text, &mut out, &JSON),
        Lang::PowerShell => code(text, &mut out, &PS),
        Lang::Python => code(text, &mut out, &PY),
        Lang::Shell => code(text, &mut out, &SH),
        Lang::Sql => code(text, &mut out, &SQL),
        Lang::Yaml => line_based(text, &mut out, yaml_line),
        Lang::CLike => code(text, &mut out, &CLIKE),
        Lang::Css => code(text, &mut out, &CSS),
    }
    out
}

fn push(out: &mut Vec<Span>, a: usize, b: usize, k: Kind) {
    if b > a {
        out.push((a, b, k));
    }
}

fn line_based(text: &str, out: &mut Vec<Span>, f: fn(&str, usize, &mut Vec<Span>)) {
    let mut start = 0;
    for line in text.split('\n') {
        f(line, start, out);
        start += line.len() + 1;
    }
}

fn is_ident(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// Zahl ab Position i (inkl. 0x…, Dezimalpunkt, Exponent). Gibt das Ende zurück.
fn number_end(b: &[u8], mut i: usize) -> usize {
    if b[i] == b'0' && i + 1 < b.len() && (b[i + 1] | 0x20) == b'x' {
        i += 2;
        while i < b.len() && (b[i].is_ascii_hexdigit() || b[i] == b'_') {
            i += 1;
        }
        return i;
    }
    while i < b.len() && (b[i].is_ascii_digit() || b[i] == b'.' || b[i] == b'_') {
        i += 1;
    }
    if i < b.len() && (b[i] | 0x20) == b'e' && i + 1 < b.len() && (b[i + 1].is_ascii_digit() || b[i + 1] == b'-' || b[i + 1] == b'+') {
        i += 2;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
    }
    i
}

// ---------------------------------------------------------------------------
// XML / HTML

fn xml(text: &str, out: &mut Vec<Span>) {
    let b = text.as_bytes();
    let n = b.len();
    let mut i = 0;
    while i < n {
        if b[i] == b'<' {
            if text[i..].starts_with("<!--") {
                let end = text[i + 4..].find("-->").map(|p| i + 4 + p + 3).unwrap_or(n);
                push(out, i, end, Kind::Comment);
                i = end;
                continue;
            }
            if text[i..].starts_with("<![CDATA[") {
                let end = text[i..].find("]]>").map(|p| i + p + 3).unwrap_or(n);
                push(out, i, i + 9, Kind::Punct);
                push(out, i + 9, end.saturating_sub(3).max(i + 9), Kind::String);
                push(out, end.saturating_sub(3).max(i + 9), end, Kind::Punct);
                i = end;
                continue;
            }
            // Tag
            let mut j = i + 1;
            if j < n && (b[j] == b'/' || b[j] == b'?' || b[j] == b'!') {
                j += 1;
            }
            push(out, i, j, Kind::Punct);
            let ns = j;
            while j < n && !b[j].is_ascii_whitespace() && b[j] != b'>' && b[j] != b'/' && !(b[j] == b'?' && b.get(j + 1) == Some(&b'>')) {
                j += 1;
            }
            push(out, ns, j, Kind::Tag);
            // Attribute
            while j < n && b[j] != b'>' {
                let c = b[j];
                if c == b'"' || c == b'\'' {
                    let s = j;
                    j += 1;
                    while j < n && b[j] != c {
                        j += 1;
                    }
                    j = (j + 1).min(n);
                    push(out, s, j, Kind::String);
                } else if c == b'/' || c == b'?' || c == b'=' {
                    push(out, j, j + 1, Kind::Punct);
                    j += 1;
                } else if c.is_ascii_whitespace() {
                    j += 1;
                } else if c == b'<' {
                    break; // kaputtes Tag – neu ansetzen
                } else {
                    let s = j;
                    while j < n && !b[j].is_ascii_whitespace() && !matches!(b[j], b'=' | b'>' | b'/' | b'"' | b'\'' | b'<') {
                        j += 1;
                    }
                    push(out, s, j, Kind::Attr);
                }
            }
            if j < n && b[j] == b'>' {
                push(out, j, j + 1, Kind::Punct);
                j += 1;
            }
            i = j;
        } else if b[i] == b'&' {
            let mut j = i + 1;
            while j < n && j - i < 12 && (b[j].is_ascii_alphanumeric() || b[j] == b'#') {
                j += 1;
            }
            if j < n && b[j] == b';' && j > i + 1 {
                push(out, i, j + 1, Kind::Entity);
                i = j + 1;
            } else {
                i += 1;
            }
        } else {
            i += 1;
        }
    }
}

// ---------------------------------------------------------------------------
// Batch

const BATCH_KW: &[&str] = &[
    "echo", "set", "if", "else", "goto", "call", "exit", "for", "in", "do", "not", "exist", "defined", "errorlevel", "setlocal",
    "endlocal", "enabledelayedexpansion", "enableextensions", "shift", "pause", "cls", "cd", "chdir", "pushd", "popd", "start",
    "title", "copy", "xcopy", "robocopy", "move", "del", "erase", "md", "mkdir", "rd", "rmdir", "ren", "rename", "type", "find",
    "findstr", "choice", "timeout", "equ", "neq", "lss", "leq", "gtr", "geq", "nul", "con", "rem", "color", "mode", "ver", "path",
    "where", "taskkill", "tasklist", "net", "reg", "sc", "attrib", "dir", "cmd", "powershell", "msiexec", "ping", "assoc", "ftype",
];

fn batch_line(line: &str, off: usize, out: &mut Vec<Span>) {
    let t = line.trim_start();
    let lead = line.len() - t.len();
    let tl = t.to_ascii_lowercase();
    if tl.starts_with("::") || tl == "rem" || tl.starts_with("rem ") || tl.starts_with("@rem ") {
        push(out, off + lead, off + line.len(), Kind::Comment);
        return;
    }
    if t.starts_with(':') {
        push(out, off + lead, off + line.len(), Kind::Label);
        return;
    }
    let b = line.as_bytes();
    let n = b.len();
    let mut i = 0;
    while i < n {
        let c = b[i];
        if c == b'"' {
            let s = i;
            i += 1;
            while i < n && b[i] != b'"' {
                i += 1;
            }
            i = (i + 1).min(n);
            push(out, off + s, off + i, Kind::String);
        } else if c == b'%' {
            // %VAR%, %~dp0, %1, %%i
            let s = i;
            i += 1;
            if i < n && b[i] == b'%' {
                i += 1;
                if i < n && b[i].is_ascii_alphabetic() {
                    i += 1;
                }
            } else if i < n && (b[i].is_ascii_digit() || b[i] == b'*') {
                i += 1;
            } else if i < n && b[i] == b'~' {
                // %~dp0, %~nx1: Modifikatoren, dann eine Ziffer
                i += 1;
                while i < n && (b[i].is_ascii_alphabetic() || b[i] == b'$' || b[i] == b':') {
                    i += 1;
                }
                if i < n && b[i].is_ascii_digit() {
                    i += 1;
                }
            } else {
                while i < n && b[i] != b'%' && b[i] != b' ' && b[i] != b'"' {
                    i += 1;
                }
                if i < n && b[i] == b'%' {
                    i += 1;
                }
            }
            push(out, off + s, off + i, Kind::Variable);
        } else if c == b'!' {
            let s = i;
            if let Some(p) = line[i + 1..].find('!') {
                let inner = &line[i + 1..i + 1 + p];
                if !inner.is_empty() && !inner.contains(' ') {
                    i = i + 2 + p;
                    push(out, off + s, off + i, Kind::Variable);
                    continue;
                }
            }
            i += 1;
        } else if c == b'@' || c == b'|' || c == b'&' || c == b'>' || c == b'<' || c == b'(' || c == b')' {
            push(out, off + i, off + i + 1, Kind::Punct);
            i += 1;
        } else if c.is_ascii_alphabetic() {
            let s = i;
            while i < n && (is_ident(b[i]) || b[i] == b'-') {
                i += 1;
            }
            let w = line[s..i].to_ascii_lowercase();
            if BATCH_KW.contains(&w.as_str()) {
                push(out, off + s, off + i, Kind::Keyword);
            }
        } else if c.is_ascii_digit() {
            let s = i;
            i = number_end(b, i);
            push(out, off + s, off + i, Kind::Number);
        } else {
            i += 1;
        }
    }
}

// ---------------------------------------------------------------------------
// CSV: jede Spalte eigene Farbe, Trennzeichen gedämpft

pub fn csv_delimiter(text: &str) -> u8 {
    let first: String = text.lines().take(5).collect::<Vec<_>>().join("\n");
    let mut best = (b',', 0usize);
    for d in [b'\t', b';', b',', b'|'] {
        let mut count = 0;
        let mut q = false;
        for &c in first.as_bytes() {
            if c == b'"' {
                q = !q;
            } else if c == d && !q {
                count += 1;
            }
        }
        if count > best.1 {
            best = (d, count);
        }
    }
    best.0
}

fn csv(text: &str, out: &mut Vec<Span>) {
    let d = csv_delimiter(text);
    let b = text.as_bytes();
    let n = b.len();
    let mut i = 0;
    let mut col = 0u8;
    let mut start = 0;
    let mut quoted = false;
    while i < n {
        let c = b[i];
        if c == b'"' {
            quoted = !quoted;
        } else if !quoted && (c == d || c == b'\n') {
            push(out, start, i, Kind::Column(col));
            if c == d {
                push(out, i, i + 1, Kind::Muted);
                col = col.wrapping_add(1);
            } else {
                col = 0;
            }
            start = i + 1;
        }
        i += 1;
    }
    push(out, start, n, Kind::Column(col));
}

// ---------------------------------------------------------------------------
// INI / Registry / TOML

fn ini_line(line: &str, off: usize, out: &mut Vec<Span>) {
    let t = line.trim_start();
    let lead = line.len() - t.len();
    if t.starts_with(';') || t.starts_with('#') {
        push(out, off + lead, off + line.len(), Kind::Comment);
        return;
    }
    if t.starts_with('[') {
        push(out, off + lead, off + line.len(), Kind::Label);
        return;
    }
    if let Some(p) = line.find(['=', ':']) {
        push(out, off + lead, off + p, Kind::Key);
        push(out, off + p, off + p + 1, Kind::Punct);
        let v = &line[p + 1..];
        let vt = v.trim();
        let vs = off + p + 1 + (v.len() - v.trim_start().len());
        let k = if vt.starts_with('"') || vt.starts_with('\'') {
            Kind::String
        } else if vt.parse::<f64>().is_ok() || vt.starts_with("dword:") || vt.starts_with("hex") {
            Kind::Number
        } else if matches!(vt.to_ascii_lowercase().as_str(), "true" | "false" | "yes" | "no" | "on" | "off") {
            Kind::Keyword
        } else {
            Kind::Normal
        };
        push(out, vs, vs + vt.len(), k);
    } else if t.starts_with("Windows Registry Editor") || t.starts_with("REGEDIT") {
        push(out, off + lead, off + line.len(), Kind::Keyword);
    }
}

// ---------------------------------------------------------------------------
// YAML

fn yaml_line(line: &str, off: usize, out: &mut Vec<Span>) {
    let t = line.trim_start();
    let lead = line.len() - t.len();
    if t.starts_with('#') {
        push(out, off + lead, off + line.len(), Kind::Comment);
        return;
    }
    if t.starts_with("---") || t.starts_with("...") {
        push(out, off + lead, off + line.len(), Kind::Punct);
        return;
    }
    let body = t.strip_prefix("- ").unwrap_or(t);
    let bstart = lead + (t.len() - body.len());
    if bstart > lead {
        push(out, off + lead, off + lead + 1, Kind::Punct);
    }
    let mut vstart = bstart;
    if let Some(p) = body.find(": ").or_else(|| body.ends_with(':').then(|| body.len() - 1)) {
        if !body.starts_with('"') && !body.starts_with('\'') {
            push(out, off + bstart, off + bstart + p, Kind::Key);
            vstart = bstart + p + 1;
        }
    }
    let rest = &line[vstart..];
    let (val, comment) = match rest.find(" #") {
        Some(p) => (&rest[..p], Some(p)),
        None => (rest, None),
    };
    let vt = val.trim();
    if !vt.is_empty() {
        let s = off + vstart + (val.len() - val.trim_start().len());
        let k = if vt.starts_with('"') || vt.starts_with('\'') {
            Kind::String
        } else if vt.parse::<f64>().is_ok() {
            Kind::Number
        } else if matches!(vt, "true" | "false" | "null" | "~" | "yes" | "no") {
            Kind::Keyword
        } else if vt.starts_with('&') || vt.starts_with('*') {
            Kind::Variable
        } else {
            Kind::Normal
        };
        push(out, s, s + vt.len(), k);
    }
    if let Some(p) = comment {
        push(out, off + vstart + p + 1, off + line.len(), Kind::Comment);
    }
}

// ---------------------------------------------------------------------------
// Log: Zeilen nach Schweregrad, Zeitstempel gedämpft

fn log_line(line: &str, off: usize, out: &mut Vec<Span>) {
    let up = line.to_ascii_uppercase();
    let has = |w: &str| {
        up.match_indices(w).any(|(p, _)| {
            let before = p == 0 || !up.as_bytes()[p - 1].is_ascii_alphabetic();
            let after = up.as_bytes().get(p + w.len()).is_none_or(|c| !c.is_ascii_alphabetic());
            before && after
        })
    };
    // Zeitstempel am Anfang (Ziffern, -, :, ., /, T, Leerzeichen, Komma)
    let b = line.as_bytes();
    let mut ts = 0;
    if b.first().is_some_and(|c| c.is_ascii_digit() || *c == b'[') {
        while ts < b.len() && (b[ts].is_ascii_digit() || matches!(b[ts], b'-' | b':' | b'.' | b'/' | b'T' | b' ' | b',' | b'[' | b']' | b'Z' | b'+')) {
            ts += 1;
        }
        if ts < 6 {
            ts = 0;
        }
    }
    push(out, off, off + ts, Kind::Muted);
    let k = if has("ERROR") || has("FATAL") || has("CRITICAL") || has("FEHLER") || has("EXCEPTION") || has("FAILED") || has("ERR") {
        Kind::Error
    } else if has("WARN") || has("WARNING") || has("WARNUNG") {
        Kind::Warning
    } else if has("INFO") {
        Kind::Info
    } else if has("DEBUG") || has("TRACE") || has("VERBOSE") {
        Kind::Muted
    } else {
        Kind::Normal
    };
    if k != Kind::Normal {
        push(out, off + ts, off + line.len(), k);
    }
}

// ---------------------------------------------------------------------------
// Markdown

fn markdown(text: &str, out: &mut Vec<Span>) {
    let mut start = 0;
    let mut fence = false;
    for line in text.split('\n') {
        let t = line.trim_start();
        let end = start + line.len();
        if t.starts_with("```") || t.starts_with("~~~") {
            fence = !fence;
            push(out, start, end, Kind::Code);
        } else if fence {
            push(out, start, end, Kind::Code);
        } else if t.starts_with('#') {
            push(out, start, end, Kind::Heading);
        } else if t.starts_with('>') {
            push(out, start, end, Kind::Comment);
        } else {
            // Aufzählungszeichen
            let lead = line.len() - t.len();
            if t.starts_with("- ") || t.starts_with("* ") || t.starts_with("+ ") {
                push(out, start + lead, start + lead + 1, Kind::Keyword);
            }
            md_inline(line, start, out);
        }
        start = end + 1;
    }
}

fn md_inline(line: &str, off: usize, out: &mut Vec<Span>) {
    let b = line.as_bytes();
    let n = b.len();
    let mut i = 0;
    while i < n {
        match b[i] {
            b'`' => {
                if let Some(p) = line[i + 1..].find('`') {
                    push(out, off + i, off + i + p + 2, Kind::Code);
                    i += p + 2;
                    continue;
                }
            }
            b'*' | b'_' if i + 1 < n && b[i + 1] == b[i] => {
                let m = &line[i..i + 2];
                if let Some(p) = line[i + 2..].find(m) {
                    push(out, off + i, off + i + p + 4, Kind::Emphasis);
                    i += p + 4;
                    continue;
                }
            }
            b'[' => {
                if let Some(p) = line[i..].find("](") {
                    if let Some(q) = line[i + p..].find(')') {
                        push(out, off + i, off + i + p + 1, Kind::Key);
                        push(out, off + i + p + 1, off + i + p + q + 1, Kind::Muted);
                        i += p + q + 1;
                        continue;
                    }
                }
            }
            _ => {}
        }
        i += 1;
    }
}

// ---------------------------------------------------------------------------
// Code-Sprachen mit gemeinsamem Tokenizer

struct CodeLang {
    line_comments: &'static [&'static str],
    block: Option<(&'static str, &'static str)>,
    quotes: &'static [u8],
    /// Dreifache Anführungszeichen (Python)
    triple: bool,
    keywords: &'static [&'static str],
    case_insensitive: bool,
    /// $variable
    dollar_vars: bool,
    /// "key": in JSON
    json_keys: bool,
    /// @Annotation / #[attr] / #include als Label
    preproc: bool,
}

const JSON: CodeLang = CodeLang {
    line_comments: &["//"],
    block: Some(("/*", "*/")),
    quotes: b"\"",
    triple: false,
    keywords: &["true", "false", "null"],
    case_insensitive: false,
    dollar_vars: false,
    json_keys: true,
    preproc: false,
};

const PS: CodeLang = CodeLang {
    line_comments: &["#"],
    block: Some(("<#", "#>")),
    quotes: b"\"'",
    triple: false,
    keywords: &[
        "begin", "break", "catch", "class", "continue", "data", "do", "dynamicparam", "else", "elseif", "end", "exit", "filter",
        "finally", "for", "foreach", "from", "function", "if", "in", "param", "process", "return", "switch", "throw", "trap", "try",
        "until", "using", "while", "-eq", "-ne", "-gt", "-ge", "-lt", "-le", "-like", "-notlike", "-match", "-notmatch", "-and", "-or",
        "-not", "-contains", "-in", "-replace", "-split", "-join", "-is", "$true", "$false", "$null",
    ],
    case_insensitive: true,
    dollar_vars: true,
    json_keys: false,
    preproc: false,
};

const PY: CodeLang = CodeLang {
    line_comments: &["#"],
    block: None,
    quotes: b"\"'",
    triple: true,
    keywords: &[
        "and", "as", "assert", "async", "await", "break", "class", "continue", "def", "del", "elif", "else", "except", "False",
        "finally", "for", "from", "global", "if", "import", "in", "is", "lambda", "None", "nonlocal", "not", "or", "pass", "raise",
        "return", "True", "try", "while", "with", "yield", "self", "print",
    ],
    case_insensitive: false,
    dollar_vars: false,
    json_keys: false,
    preproc: true,
};

const SH: CodeLang = CodeLang {
    line_comments: &["#"],
    block: None,
    quotes: b"\"'",
    triple: false,
    keywords: &[
        "if", "then", "else", "elif", "fi", "for", "in", "do", "done", "while", "until", "case", "esac", "function", "return", "exit",
        "export", "local", "readonly", "echo", "cd", "source", "set", "unset", "shift", "true", "false", "sudo", "FROM", "RUN", "CMD",
        "COPY", "ADD", "ENV", "WORKDIR", "EXPOSE", "ENTRYPOINT", "ARG", "LABEL", "USER", "VOLUME",
    ],
    case_insensitive: false,
    dollar_vars: true,
    json_keys: false,
    preproc: false,
};

const SQL: CodeLang = CodeLang {
    line_comments: &["--"],
    block: Some(("/*", "*/")),
    quotes: b"'\"",
    triple: false,
    keywords: &[
        "select", "from", "where", "and", "or", "not", "insert", "into", "values", "update", "set", "delete", "create", "table", "view",
        "index", "drop", "alter", "add", "column", "primary", "key", "foreign", "references", "join", "inner", "left", "right", "outer",
        "full", "on", "as", "group", "by", "order", "having", "limit", "offset", "distinct", "union", "all", "case", "when", "then",
        "else", "end", "null", "is", "in", "like", "between", "exists", "asc", "desc", "count", "sum", "avg", "min", "max", "begin",
        "commit", "rollback", "transaction", "declare", "procedure", "function", "returns", "return", "if", "top", "with", "default",
        "constraint", "unique", "check", "int", "integer", "varchar", "nvarchar", "char", "text", "date", "datetime", "decimal",
        "numeric", "float", "bit", "boolean", "true", "false", "go", "use", "exec", "execute", "truncate", "cross", "over", "partition",
    ],
    case_insensitive: true,
    dollar_vars: false,
    json_keys: false,
    preproc: false,
};

const CLIKE: CodeLang = CodeLang {
    line_comments: &["//"],
    block: Some(("/*", "*/")),
    quotes: b"\"'`",
    triple: false,
    keywords: &[
        "abstract", "as", "async", "await", "bool", "break", "byte", "case", "catch", "char", "class", "const", "continue", "default",
        "delete", "do", "double", "dyn", "else", "enum", "export", "extends", "extern", "false", "final", "finally", "float", "fn",
        "for", "foreach", "func", "function", "get", "go", "if", "impl", "implements", "import", "in", "instanceof", "int", "interface",
        "internal", "is", "let", "long", "loop", "match", "mod", "mut", "namespace", "new", "null", "nullptr", "object", "out",
        "override", "package", "private", "protected", "pub", "public", "readonly", "ref", "return", "self", "Self", "set", "short",
        "static", "string", "struct", "super", "switch", "this", "throw", "throws", "trait", "true", "try", "type", "typeof", "uint",
        "undefined", "unsafe", "use", "using", "var", "virtual", "void", "volatile", "where", "while", "yield", "u8", "u16", "u32",
        "u64", "usize", "i8", "i16", "i32", "i64", "isize", "f32", "f64", "str", "String", "Vec", "Option", "Some", "None", "Ok", "Err",
        "Result", "val", "fun", "when", "auto", "unsigned", "signed", "sizeof", "template", "typename", "constexpr", "inline",
    ],
    case_insensitive: false,
    dollar_vars: false,
    json_keys: false,
    preproc: true,
};

const CSS: CodeLang = CodeLang {
    line_comments: &[],
    block: Some(("/*", "*/")),
    quotes: b"\"'",
    triple: false,
    keywords: &["!important", "inherit", "initial", "none", "auto", "solid", "block", "flex", "grid", "absolute", "relative", "fixed"],
    case_insensitive: true,
    dollar_vars: true,
    json_keys: false,
    preproc: true,
};

fn code(text: &str, out: &mut Vec<Span>, l: &CodeLang) {
    let b = text.as_bytes();
    let n = b.len();
    let mut i = 0;
    let mut line_start = true;
    while i < n {
        let c = b[i];
        if c == b'\n' {
            line_start = true;
            i += 1;
            continue;
        }
        if c == b' ' || c == b'\t' || c == b'\r' {
            i += 1;
            continue;
        }
        let at_line_start = line_start;
        line_start = false;
        let rest = &text[i..];
        if let Some((open, close)) = l.block {
            if rest.starts_with(open) {
                let end = text[i + open.len()..].find(close).map(|p| i + open.len() + p + close.len()).unwrap_or(n);
                push(out, i, end, Kind::Comment);
                i = end;
                continue;
            }
        }
        if l.line_comments.iter().any(|m| rest.starts_with(m)) && !(l.dollar_vars && i > 0 && b[i - 1] == b'$') {
            // „#!“ in Python ist auch ein Kommentar; „#[“ in Rust nicht – das ist preproc bei CLike (kein # Kommentar dort)
            let end = text[i..].find('\n').map(|p| i + p).unwrap_or(n);
            push(out, i, end, Kind::Comment);
            i = end;
            continue;
        }
        if l.quotes.contains(&c) {
            let s = i;
            if l.triple && rest.len() >= 3 && b[i + 1] == c && b[i + 2] == c {
                let pat = &text[i..i + 3];
                let end = text[i + 3..].find(pat).map(|p| i + 3 + p + 3).unwrap_or(n);
                push(out, s, end, Kind::String);
                i = end;
                continue;
            }
            i += 1;
            // Backtick-Strings dürfen mehrzeilig sein, andere enden am Zeilenende
            while i < n && b[i] != c && (b[i] != b'\n' || c == b'`') {
                if b[i] == b'\\' && c != b'\'' || (b[i] == b'\\' && l.quotes.len() > 1) {
                    i += 1;
                }
                i += 1;
            }
            i = (i + 1).min(n);
            let mut kind = Kind::String;
            if l.json_keys {
                let mut j = i;
                while j < n && (b[j] == b' ' || b[j] == b'\t') {
                    j += 1;
                }
                if j < n && b[j] == b':' {
                    kind = Kind::Key;
                }
            }
            push(out, s, i, kind);
            continue;
        }
        if l.dollar_vars && c == b'$' {
            let s = i;
            i += 1;
            if i < n && b[i] == b'{' {
                while i < n && b[i] != b'}' && b[i] != b'\n' {
                    i += 1;
                }
                i = (i + 1).min(n);
            } else {
                while i < n && (is_ident(b[i]) || b[i] == b':') {
                    i += 1;
                }
            }
            let w = &text[s..i];
            let kw = l.keywords.iter().any(|k| k.eq_ignore_ascii_case(w));
            push(out, s, i, if kw { Kind::Keyword } else { Kind::Variable });
            continue;
        }
        if l.preproc && ((c == b'#' && (at_line_start || b.get(i + 1) == Some(&b'['))) || c == b'@') {
            let s = i;
            i += 1;
            if i < n && b[i] == b'[' {
                while i < n && b[i] != b']' && b[i] != b'\n' {
                    i += 1;
                }
                i = (i + 1).min(n);
            } else {
                while i < n && (is_ident(b[i]) || b[i] == b'-') {
                    i += 1;
                }
            }
            push(out, s, i, Kind::Label);
            continue;
        }
        if c.is_ascii_digit() {
            let s = i;
            i = number_end(b, i);
            while i < n && b[i].is_ascii_alphabetic() {
                i += 1; // Suffixe wie 10px, 5u32, 1.0f
            }
            push(out, s, i, Kind::Number);
            continue;
        }
        if is_ident(c) || (c == b'-' && l.case_insensitive && i + 1 < n && b[i + 1].is_ascii_alphabetic()) || (c == b'!' && l.dollar_vars) {
            let s = i;
            i += 1;
            while i < n && (is_ident(b[i]) || (b[i] == b'-' && l.case_insensitive)) {
                i += 1;
            }
            let w = &text[s..i];
            let kw = if l.case_insensitive { l.keywords.iter().any(|k| k.eq_ignore_ascii_case(w)) } else { l.keywords.contains(&w) };
            if kw {
                push(out, s, i, Kind::Keyword);
            }
            continue;
        }
        // Mehrbyte-Zeichen sauber überspringen
        i += text[i..].chars().next().map(|ch| ch.len_utf8()).unwrap_or(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(text: &str, lang: Lang) -> Vec<(String, Kind)> {
        highlight(text, lang).into_iter().map(|(a, b, k)| (text[a..b].to_string(), k)).collect()
    }

    #[test]
    fn xml_basic() {
        let k = kinds(r#"<a href="x">&amp;<!-- c --></a>"#, Lang::Xml);
        assert!(k.contains(&("a".into(), Kind::Tag)));
        assert!(k.contains(&("href".into(), Kind::Attr)));
        assert!(k.contains(&("\"x\"".into(), Kind::String)));
        assert!(k.contains(&("&amp;".into(), Kind::Entity)));
        assert!(k.contains(&("<!-- c -->".into(), Kind::Comment)));
    }

    #[test]
    fn batch_basic() {
        let k = kinds("@echo off\nrem hi\n:start\nset X=%PATH%\nif exist \"a b\" goto start", Lang::Batch);
        assert!(k.contains(&("echo".into(), Kind::Keyword)));
        assert!(k.contains(&("rem hi".into(), Kind::Comment)));
        assert!(k.contains(&(":start".into(), Kind::Label)));
        assert!(k.contains(&("%PATH%".into(), Kind::Variable)));
        assert!(k.contains(&("\"a b\"".into(), Kind::String)));
    }

    #[test]
    fn csv_columns() {
        let k = kinds("a;\"b;c\";d\n1;2;3", Lang::Csv);
        assert_eq!(k[0], ("a".into(), Kind::Column(0)));
        assert!(k.contains(&("\"b;c\"".into(), Kind::Column(1))));
        assert!(k.contains(&("3".into(), Kind::Column(2))));
    }

    #[test]
    fn json_keys() {
        let k = kinds("{\"a\": \"b\", \"n\": 12, \"t\": true}", Lang::Json);
        assert!(k.contains(&("\"a\"".into(), Kind::Key)));
        assert!(k.contains(&("\"b\"".into(), Kind::String)));
        assert!(k.contains(&("12".into(), Kind::Number)));
        assert!(k.contains(&("true".into(), Kind::Keyword)));
    }

    #[test]
    fn no_panic_on_unicode() {
        for l in Lang::ALL {
            let _ = highlight("ä€😀 \"unterminated\n<tag a='ö\n# x\n$ü %ä", l);
        }
    }

    #[test]
    fn spans_ordered() {
        let text = std::fs::read_to_string(file!()).unwrap();
        for l in Lang::ALL {
            let s = highlight(&text, l);
            let mut last = 0;
            for (a, b, _) in s {
                assert!(a >= last && b > a && text.is_char_boundary(a) && text.is_char_boundary(b), "{l:?}");
                last = b;
            }
        }
    }
}
