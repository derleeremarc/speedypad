//! Textdateien lesen und schreiben: Kodierung und Zeilenenden erkennen und beibehalten.
//!
//! Wird auch von der Vorschaubild-DLL (thumbs/) eingebunden – daher nur `std` + `encoding_rs`.

#![allow(dead_code)]

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, serde::Serialize, serde::Deserialize)]
pub enum Encoding {
    #[default]
    Utf8,
    Utf8Bom,
    Utf16Le,
    Utf16Be,
    /// Windows-1252 („ANSI“ auf westeuropäischen Systemen)
    Ansi,
}

impl Encoding {
    pub const ALL: [Encoding; 5] = [Encoding::Utf8, Encoding::Utf8Bom, Encoding::Utf16Le, Encoding::Utf16Be, Encoding::Ansi];

    pub fn label(self) -> &'static str {
        match self {
            Encoding::Utf8 => "UTF-8",
            Encoding::Utf8Bom => "UTF-8 BOM",
            Encoding::Utf16Le => "UTF-16 LE",
            Encoding::Utf16Be => "UTF-16 BE",
            Encoding::Ansi => "ANSI (Windows-1252)",
        }
    }

    pub fn short(self) -> &'static str {
        match self {
            Encoding::Ansi => "ANSI",
            e => e.label(),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, serde::Serialize, serde::Deserialize)]
pub enum Eol {
    #[default]
    CrLf,
    Lf,
    Cr,
}

impl Eol {
    pub const ALL: [Eol; 3] = [Eol::CrLf, Eol::Lf, Eol::Cr];

    pub fn label(self) -> &'static str {
        match self {
            Eol::CrLf => "Windows (CRLF)",
            Eol::Lf => "Unix (LF)",
            Eol::Cr => "Mac (CR)",
        }
    }

    pub fn short(self) -> &'static str {
        match self {
            Eol::CrLf => "CRLF",
            Eol::Lf => "LF",
            Eol::Cr => "CR",
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Eol::CrLf => "\r\n",
            Eol::Lf => "\n",
            Eol::Cr => "\r",
        }
    }
}

/// Erkennt die Kodierung: BOM, gültiges UTF-8, UTF-16 ohne BOM (viele Nullbytes), sonst ANSI.
pub fn detect(bytes: &[u8]) -> Encoding {
    if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        return Encoding::Utf8Bom;
    }
    if bytes.starts_with(&[0xFF, 0xFE]) {
        return Encoding::Utf16Le;
    }
    if bytes.starts_with(&[0xFE, 0xFF]) {
        return Encoding::Utf16Be;
    }
    // UTF-16 ohne BOM: in westlichem Text ist jedes zweite Byte 0
    let sample = &bytes[..bytes.len().min(4096)];
    if sample.len() >= 4 {
        let even_zero = sample.iter().step_by(2).filter(|&&b| b == 0).count();
        let odd_zero = sample.iter().skip(1).step_by(2).filter(|&&b| b == 0).count();
        let half = sample.len() / 2;
        if odd_zero > half * 2 / 5 && even_zero < half / 10 {
            return Encoding::Utf16Le;
        }
        if even_zero > half * 2 / 5 && odd_zero < half / 10 {
            return Encoding::Utf16Be;
        }
    }
    // Bei abgeschnittenen Daten (Vorschaubild) darf das letzte Zeichen unvollständig sein
    match std::str::from_utf8(bytes) {
        Ok(_) => Encoding::Utf8,
        Err(e) if e.error_len().is_none() && bytes.len() - e.valid_up_to() < 4 => Encoding::Utf8,
        Err(_) => Encoding::Ansi,
    }
}

/// Bytes mit der gegebenen Kodierung in Text umwandeln (ohne BOM, Zeilenenden unverändert).
pub fn decode_with(bytes: &[u8], enc: Encoding) -> String {
    let (e, skip) = match enc {
        Encoding::Utf8 => (encoding_rs::UTF_8, 0),
        Encoding::Utf8Bom => (encoding_rs::UTF_8, if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) { 3 } else { 0 }),
        Encoding::Utf16Le => (encoding_rs::UTF_16LE, if bytes.starts_with(&[0xFF, 0xFE]) { 2 } else { 0 }),
        Encoding::Utf16Be => (encoding_rs::UTF_16BE, if bytes.starts_with(&[0xFE, 0xFF]) { 2 } else { 0 }),
        Encoding::Ansi => (encoding_rs::WINDOWS_1252, 0),
    };
    let (s, _) = e.decode_without_bom_handling(&bytes[skip..]);
    s.into_owned()
}

/// Häufigstes Zeilenende im Text (Standard: CRLF).
pub fn detect_eol(s: &str) -> Eol {
    let b = s.as_bytes();
    let (mut crlf, mut lf, mut cr) = (0usize, 0usize, 0usize);
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'\r' if b.get(i + 1) == Some(&b'\n') => {
                crlf += 1;
                i += 1;
            }
            b'\r' => cr += 1,
            b'\n' => lf += 1,
            _ => {}
        }
        i += 1;
    }
    if lf > crlf && lf >= cr {
        Eol::Lf
    } else if cr > crlf && cr > lf {
        Eol::Cr
    } else {
        Eol::CrLf
    }
}

/// Alle Zeilenenden auf `\n` vereinheitlichen (so arbeitet der Editor intern).
pub fn normalize(s: &str) -> String {
    if !s.contains('\r') {
        return s.to_string();
    }
    s.replace("\r\n", "\n").replace('\r', "\n")
}

/// Datei-Inhalt laden: (Text mit `\n`, Kodierung, Zeilenende).
pub fn decode(bytes: &[u8]) -> (String, Encoding, Eol) {
    let enc = detect(bytes);
    let raw = decode_with(bytes, enc);
    let eol = detect_eol(&raw);
    (normalize(&raw), enc, eol)
}

/// Text (mit `\n`) in Bytes der gewünschten Kodierung und mit dem gewünschten Zeilenende wandeln.
/// `Err` enthält die Zeichen, die in ANSI nicht darstellbar sind.
pub fn encode(text: &str, enc: Encoding, eol: Eol) -> Result<Vec<u8>, String> {
    let s = if eol == Eol::Lf { std::borrow::Cow::Borrowed(text) } else { std::borrow::Cow::Owned(text.replace('\n', eol.as_str())) };
    Ok(match enc {
        Encoding::Utf8 => s.as_bytes().to_vec(),
        Encoding::Utf8Bom => {
            let mut v = vec![0xEF, 0xBB, 0xBF];
            v.extend_from_slice(s.as_bytes());
            v
        }
        Encoding::Utf16Le => {
            let mut v = vec![0xFF, 0xFE];
            for u in s.encode_utf16() {
                v.extend_from_slice(&u.to_le_bytes());
            }
            v
        }
        Encoding::Utf16Be => {
            let mut v = vec![0xFE, 0xFF];
            for u in s.encode_utf16() {
                v.extend_from_slice(&u.to_be_bytes());
            }
            v
        }
        Encoding::Ansi => {
            let (b, _, bad) = encoding_rs::WINDOWS_1252.encode(&s);
            if bad {
                let mut missing: Vec<char> = s.chars().filter(|c| !c.is_ascii() && encoding_rs::WINDOWS_1252.encode(&c.to_string()).2).collect();
                missing.dedup();
                missing.truncate(12);
                return Err(missing.into_iter().collect());
            }
            b.into_owned()
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_all() {
        let text = "Grüezi\nZeile 2 – €\n";
        for enc in Encoding::ALL {
            for eol in Eol::ALL {
                let b = encode(text, enc, eol).unwrap();
                let (t, e, l) = decode(&b);
                assert_eq!(t, text, "{enc:?} {eol:?}");
                // UTF-8 ohne BOM und ANSI sind bei reinem Text nicht immer unterscheidbar – hier schon (ü)
                assert_eq!(e, enc, "{enc:?} {eol:?}");
                assert_eq!(l, eol, "{enc:?} {eol:?}");
            }
        }
    }

    #[test]
    fn ansi_detect() {
        let b = [b'G', b'r', 0xFC, b'e', b'z', b'i'];
        let (t, e, _) = decode(&b);
        assert_eq!(e, Encoding::Ansi);
        assert_eq!(t, "Grüezi");
    }

    #[test]
    fn ansi_unencodable() {
        assert!(encode("Hallo 你", Encoding::Ansi, Eol::CrLf).is_err());
    }
}
