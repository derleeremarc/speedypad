# SpeedyPad – Website

Statische Website (Deutsch/Englisch) für https://speedypad.sabineundmarc.ch – gleiches Gerüst wie die Websites von
SpeedyPDF, SpeedyCapture und SpeedyVisual, mit der dezent hellgelben Akzentfarbe von SpeedyPad.

```
public/
  index.html, en/index.html       Startseite (englischsprachige Browser werden beim Erstbesuch auf /en/ geleitet)
  datenschutz/, en/privacy/       Datenschutz & Disclaimer
  download/                       Windows-Installer (legt build-installer.ps1 hinein)
  img/                            Screenshots (WebP), Logo, Speedy-Foto, Logos der Geschwister-Apps
screenshots/                      Originale (PNG) inkl. speedy-original.jpg
server/                           docker-compose.yml, nginx-docker.conf, speedypad.caddy
deploy.ps1                        Hochladen und Container starten
```

## Server

Gleicher Server/Caddy wie die anderen (DNS `speedypad.sabineundmarc.ch -> 80.47.224.123`).
Container `speedypad-web` unter `/opt/speedypad`, Caddy-Block in `/opt/proxy/sites/speedypad.caddy`.

```powershell
.\deploy.ps1 -Server root@80.47.224.123
```

## Neue Version

1. Version in `Cargo.toml` erhöhen, `build-installer.ps1` ausführen (Installer, Größe, SHA-256 werden eingetragen).
2. `deploy.ps1` ausführen. Bei CSS/JS-Änderungen `?v=…` in den HTML-Dateien erhöhen.

## Geschwister-Apps

SpeedyPDF, SpeedyCapture und SpeedyVisual verlinken auf SpeedyPad (Navigation, Karten «Auch nach Speedy benannt»,
Fusszeile, Datenschutzseiten) und umgekehrt. Kommt eine weitere App dazu: auf allen Websites ergänzen.
