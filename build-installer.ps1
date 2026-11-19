# Baut SpeedyPad (Release) und den Windows-Installer nach dist\
# Fehler von cargo/ISCC werden über $LASTEXITCODE geprüft (PowerShell 5.1 hält
# Statusausgaben auf stderr sonst für Fehler)
$ErrorActionPreference = "Continue"
Set-Location $PSScriptRoot
$env:Path += ";$env:USERPROFILE\.cargo\bin"

$version = (Select-String -Path Cargo.toml -Pattern '^version = "(.+)"').Matches[0].Groups[1].Value
Write-Host "SpeedyPad $version - Tests ..."
cargo test --release
if ($LASTEXITCODE -ne 0) { throw "Tests fehlgeschlagen" }
Write-Host "Release-Build ..."
cargo build --release
if ($LASTEXITCODE -ne 0) { throw "cargo build fehlgeschlagen" }
Write-Host "Vorschaubild-Erweiterung bauen ..."
Push-Location thumbs
cargo build --release
$rc = $LASTEXITCODE
Pop-Location
if ($rc -ne 0) { throw "Build der Vorschaubild-DLL fehlgeschlagen" }

# Sparse Package für das neue Windows-11-Kontextmenü (ohne Programmdateien)
Write-Host "Kontextmenü-Paket bauen ..."
$makeappx = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\*\x64\makeappx.exe" -ErrorAction SilentlyContinue |
    Sort-Object FullName -Descending | Select-Object -First 1 -ExpandProperty FullName
if (-not $makeappx) { throw "makeappx.exe nicht gefunden (Windows SDK installieren)" }
$stage = Join-Path $PSScriptRoot "target\sparse"
Remove-Item $stage -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force $stage | Out-Null
Copy-Item installer\sparse\*.png $stage
$manifest = [IO.File]::ReadAllText((Join-Path $PSScriptRoot "installer\sparse\AppxManifest.xml")).Replace("@VERSION@", "$version.0")
[IO.File]::WriteAllText((Join-Path $stage "AppxManifest.xml"), $manifest, (New-Object System.Text.UTF8Encoding($false)))
$msix = Join-Path $PSScriptRoot "target\SpeedyPad-ContextMenu.msix"
& $makeappx pack /o /nv /d $stage /p $msix | Out-Null
if ($LASTEXITCODE -ne 0) { throw "makeappx fehlgeschlagen" }

# Signieren mit Wegwerf-Zertifikat: Windows installiert Pakete mit App-Eintrag nur signiert.
# Der private Schlüssel existiert nur während dieses Builds – mit ihm lässt sich danach
# nichts anderes signieren, dem Zielrechner vertrauen. Ausgeliefert wird nur das .cer.
$signtool = Join-Path (Split-Path $makeappx) "signtool.exe"
$cert = New-SelfSignedCertificate -Type Custom -Subject "CN=SpeedyPad" -FriendlyName "SpeedyPad Context Menu" `
    -KeyUsage DigitalSignature -KeyExportPolicy Exportable -CertStoreLocation Cert:\CurrentUser\My `
    -NotAfter (Get-Date).AddYears(30) -TextExtension @("2.5.29.37={text}1.3.6.1.5.5.7.3.3", "2.5.29.19={text}")
$pfx = Join-Path $stage "sign.pfx"
$pw = [Convert]::ToBase64String((1..24 | ForEach-Object { [byte](Get-Random -Maximum 256) }))
try {
    Export-PfxCertificate -Cert $cert -FilePath $pfx -Password (ConvertTo-SecureString $pw -AsPlainText -Force) | Out-Null
    Export-Certificate -Cert $cert -FilePath (Join-Path $PSScriptRoot "target\SpeedyPad-ContextMenu.cer") | Out-Null
    & $signtool sign /q /fd SHA256 /f $pfx /p $pw $msix
    if ($LASTEXITCODE -ne 0) { throw "Signieren des Kontextmenü-Pakets fehlgeschlagen" }
} finally {
    Remove-Item $pfx -Force -ErrorAction SilentlyContinue
    Remove-Item "Cert:\CurrentUser\My\$($cert.Thumbprint)" -DeleteKey -ErrorAction SilentlyContinue
}

$iscc = @(
    "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe",
    "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe",
    "$env:ProgramFiles\Inno Setup 6\ISCC.exe"
) | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $iscc) { throw "Inno Setup 6 nicht gefunden (winget install JRSoftware.InnoSetup)" }

& $iscc "/DAppVersion=$version" installer\SpeedyPad.iss
if ($LASTEXITCODE -ne 0) { throw "Installer-Build fehlgeschlagen" }
Write-Host "Fertig: dist\SpeedyPad-Setup-$version.exe"

# Website: neuesten Installer nach public\download legen und Download-Angaben nachführen
$web = Join-Path $PSScriptRoot "website\public"
if (Test-Path $web) {
    $setup = Join-Path $PSScriptRoot "dist\SpeedyPad-Setup-$version.exe"
    $dl = Join-Path $web "download"
    New-Item -ItemType Directory -Force $dl | Out-Null
    Get-ChildItem $dl -Filter "SpeedyPad-Setup-*.exe" | Remove-Item -Force
    Copy-Item $setup $dl
    $hash = (Get-FileHash $setup -Algorithm SHA256).Hash.ToLower()
    $mb = [math]::Round((Get-Item $setup).Length / 1MB, 1)
    $mbDe = $mb.ToString("0.0", [Globalization.CultureInfo]::InvariantCulture).Replace(".", ",")
    $mbEn = $mb.ToString("0.0", [Globalization.CultureInfo]::InvariantCulture)
    $utf8 = New-Object System.Text.UTF8Encoding($false)
    foreach ($seite in @(@{ Datei = "index.html"; Groesse = "Gr$([char]0xF6)sse"; MB = $mbDe }, @{ Datei = "en\index.html"; Groesse = "Size"; MB = $mbEn })) {
        $f = Join-Path $web $seite.Datei
        if (-not (Test-Path $f)) { continue }
        $html = [IO.File]::ReadAllText($f, $utf8)
        $html = [regex]::Replace($html, 'SpeedyPad-Setup-[0-9.]+\.exe', "SpeedyPad-Setup-$version.exe")
        $html = [regex]::Replace($html, '(<li><span>Version</span><span>)[^<]*(</span></li>)', "`${1}$version`${2}")
        $html = [regex]::Replace($html, "(<li><span>$($seite.Groesse)</span><span>)[^<]*(</span></li>)", "`${1}$($seite.MB) MB`${2}")
        $html = [regex]::Replace($html, '(<details class="hash">.*?<code>Get-FileHash</code>.*?<code>)[0-9a-f]{64}(</code>)', "`${1}$hash`${2}", 'Singleline')
        [IO.File]::WriteAllText($f, $html, $utf8)
    }
    Write-Host "Website: download\SpeedyPad-Setup-$version.exe ($mbEn MB, SHA-256 $hash)"
}
