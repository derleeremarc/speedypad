@echo off
setlocal enabledelayedexpansion
:: Sichert die Dokumente jeden Abend auf das NAS
set QUELLE=%USERPROFILE%\Documents
set ZIEL=\\nas\backup\%COMPUTERNAME%
set LOG=%~dp0backup.log

if not exist "%ZIEL%" (
    echo Ziel nicht erreichbar: %ZIEL%
    goto :fehler
)

echo [%date% %time%] Start >> "%LOG%"
robocopy "%QUELLE%" "%ZIEL%" /MIR /R:2 /W:5 /NP /LOG+:"%LOG%"
if %errorlevel% geq 8 goto :fehler

for %%f in ("%ZIEL%\*.tmp") do del "%%f"
echo Fertig. Speedy darf weiterschlafen.
exit /b 0

:fehler
echo Sicherung fehlgeschlagen (Code !errorlevel!)
exit /b 1
