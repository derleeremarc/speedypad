# SpeedyPad

Schlanker Texteditor für Windows – geschrieben in Rust (egui), im Stil von SpeedyPDF mit dezent hellgelber
Akzentfarbe. Deutsch und Englisch (Katzen-Menü → Sprache).

## Funktionen

- **Tabs, die bleiben**: Beim Schließen des Fensters wird nie gefragt – offene Tabs inkl. ungespeicherter Inhalte
  sind beim nächsten Start wieder da (`%APPDATA%\SpeedyPad\session.json` + `backup\<id>.txt`).
  Tabs per Ziehen sortieren, Mittelklick/Strg+W schließt, Strg+Umschalt+T öffnet den zuletzt geschlossenen wieder.
- **Ein Fenster**: weitere Starts (Doppelklick, „Edit with SpeedyPad“) öffnen ihre Dateien als neue Tabs.
- **Hervorhebung** (`src/syntax.rs`): XML/HTML, Batch, CSV (Spaltenfarben, Trennzeichen erkannt), INI/.reg, JSON,
  Log (Fehler/Warnungen), Markdown, PowerShell, Python, Shell, SQL, YAML, CSS, C-artige Sprachen. Über 2 MB ohne.
- **Kodierung** (`src/textfile.rs`): UTF-8 (±BOM), UTF-16 LE/BE, ANSI (Windows-1252) und CRLF/LF/CR werden erkannt
  und beim Speichern beibehalten; umstellen/neu laden über die Statusleiste.
- Suchen/Ersetzen (Groß/klein, ganze Wörter, Regex mit `$1`), Gehe zu Zeile, Zeile duplizieren, Zeilennummern,
  Zeilenumbruch, Zoom (Strg+Mausrad), Drucken (über den Windows-Editor auf den Standarddrucker),
  Hinweis bei außerhalb geänderten/gelöschten Dateien (unveränderte Tabs werden still neu geladen).

## Windows-Integration (Installer)

- Kontextmenü **„Edit with SpeedyPad“** für alle Dateien (Windows 11: unter „Weitere Optionen anzeigen“).
- **Standard-Apps**: SpeedyPad ist für .txt .log .csv .xml .json .ini .md registriert; „Als Standard festlegen“
  öffnet die Windows-Einstellungen (Windows lässt Programme sich nicht selbst eintragen).
  .bat/.cmd/.ps1 stehen nur unter „Öffnen mit“ – damit Skripte per Doppelklick weiterhin laufen.
- **Vorschaubilder** im Explorer (`thumbs/`, Thumbnail-Provider-DLL): erste Zeilen mit Syntaxfarben für
  .txt .log .csv .tsv .xml .json .ini .cfg .md .bat .cmd .ps1 .config .yml .yaml .sql
  (nur, wo noch kein anderer Anbieter eingetragen ist).

## macOS und Linux

Gleiche Oberfläche und Funktionen. Unterschiede:

| | macOS (ab 11, Apple Silicon und Intel) | Linux (x86_64) |
|---|---|---|
| Kürzel | ⌘ statt Strg (⌘S, ⌘F …) | wie Windows |
| Dateien öffnen | Finder („Öffnen mit“, aufs Dock-Symbol ziehen) | `speedypad datei.txt`, Dateimanager |
| Standardprogramm | im Finder: „Informationen“ → „Öffnen mit“ → „Alle ändern“ | Menü „Als Standard-Editor festlegen“ (`xdg-mime`) |
| Drucken | Standarddrucker über CUPS (`lp`) | Standarddrucker über CUPS (`lp`) |
| Ausführen | `.sh`, `.command`, `.py` … in Terminal | `.sh`, `.py` … im Terminal des Systems |
| Daten | `~/Library/Application Support/SpeedyPad` | `~/.config/speedypad` |

Bauen: `./build-mac.sh` (signiert, notarisiert, DMG; `--dev` = unsigniert) bzw. `./build-linux.sh`
(AppImage und .deb). Normalerweise über GitHub Actions („macOS-DMG“, „Linux-Pakete“ → Run workflow);
Signier-Secrets wie bei SpeedyPDF.

## Bauen

Voraussetzungen: Rust (MSVC), Visual Studio Build Tools (C++), Inno Setup 6.

```powershell
.\build-installer.ps1        # Tests, Release, thumbs-DLL, dist\SpeedyPad-Setup-<version>.exe
                             # + Kopie nach website\public\download (Version, Größe, SHA-256 auf der Website)
cargo run -- datei.txt       # Entwicklung
cargo test                   # Kodierungen, Hervorhebung
cd thumbs; cargo run --release --example probe -- <ordner>   # Vorschaubilder der Demo-Dateien als PNG
```

Icons neu erzeugen (aus `assets/speedypad.svg`, `assets/text-document.svg`): `cd tools/mkicon; cargo run --release`

Website-Screenshots: `SPEEDYPAD_DEMO=xml|csv|find|txt` öffnet Demo-Dateien aus `assets/demo` (Sitzung und
Einstellungen bleiben unberührt, Fenster 800×520), `SPEEDYPAD_LANG=de|en`.

## Aufbau

| Datei | Inhalt |
|---|---|
| `src/app.rs` | Tabs, Öffnen/Speichern, Sitzung, Suchen/Ersetzen |
| `src/app/ui.rs` | Oberfläche: Leisten, Tabs, Editor mit Zeilennummern, Dialoge, Farben |
| `src/syntax.rs`, `src/textfile.rs` | Hervorhebung, Kodierung (auch von `thumbs/` eingebunden) |
| `src/settings.rs` | `%APPDATA%\SpeedyPad`: Einstellungen, Sitzung, Sicherungen |
| `src/instance.rs`, `src/winsys.rs` | ein Fenster für alle Dateien, Standard-Apps, Explorer, Drucken |
| `thumbs/` | Explorer-Vorschaubilder (COM-DLL) |
| `installer/SpeedyPad.iss` | Inno Setup inkl. Registrierung |
