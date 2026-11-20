; Inno-Setup-Skript für SpeedyPad
; Bauen: build-installer.ps1 im Projektordner ausführen

#define AppName "SpeedyPad"
#ifndef AppVersion
  #define AppVersion "1.0.0"
#endif
#define AppExe "SpeedyPad.exe"
#define ProgId "SpeedyPad.Text"
#define ThumbClsid "{{8D2C4F61-3A7B-4E19-B5C2-6F0E9A1D7B34}"
#define ThumbIid "{{e357fccd-a995-4576-b01f-234630154e96}"

[Setup]
AppId={{3E8A51C2-7D94-4B6F-A2E1-9C5D0F7B4A86}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
AppPublisher=SpeedyPad
AppPublisherURL=https://speedypad.sabineundmarc.ch
DefaultDirName={autopf}\{#AppName}
DefaultGroupName={#AppName}
DisableProgramGroupPage=yes
PrivilegesRequired=admin
PrivilegesRequiredOverridesAllowed=dialog
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
ChangesAssociations=yes
SetupIconFile=..\assets\speedypad.ico
UninstallDisplayIcon={app}\{#AppExe}
UninstallDisplayName={#AppName}
OutputDir=..\dist
OutputBaseFilename=SpeedyPad-Setup-{#AppVersion}
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
ShowLanguageDialog=auto
CloseApplications=force
RestartApplications=no

[Languages]
Name: "de"; MessagesFile: "compiler:Languages\German.isl"
Name: "en"; MessagesFile: "compiler:Default.isl"

[CustomMessages]
de.DesktopIcon=Verknüpfung auf dem &Desktop erstellen
en.DesktopIcon=Create a &desktop shortcut
de.ExtraIcons=Zusätzliche Verknüpfungen:
en.ExtraIcons=Additional shortcuts:
de.ContextMenu=„Edit with SpeedyPad“ im Kontextmenü des Explorers
en.ContextMenu="Edit with SpeedyPad" in the Explorer context menu
de.Thumbs=Vorschaubilder für Textdateien im Explorer (große Symbole)
en.Thumbs=Previews of text files in Explorer (large icons)
de.Integration=Windows-Integration:
en.Integration=Windows integration:
de.SetDefault=SpeedyPad als Standard-Editor festlegen (öffnet die Windows-Einstellungen)
en.SetDefault=Make SpeedyPad the default editor (opens Windows Settings)
de.LaunchNow=SpeedyPad jetzt starten
en.LaunchNow=Launch SpeedyPad now
de.DocType=Textdokument
en.DocType=Text document
de.AppDesc=Schneller, schlanker Texteditor mit Tabs
en.AppDesc=Fast, lean text editor with tabs

[Tasks]
Name: "contextmenu"; Description: "{cm:ContextMenu}"; GroupDescription: "{cm:Integration}"
Name: "thumbs"; Description: "{cm:Thumbs}"; GroupDescription: "{cm:Integration}"
Name: "desktopicon"; Description: "{cm:DesktopIcon}"; GroupDescription: "{cm:ExtraIcons}"; Flags: unchecked

[Files]
Source: "..\target\release\{#AppExe}"; DestDir: "{app}"; Flags: ignoreversion
; Explorer hält die DLL ggf. geladen -> Ersetzen beim Neustart
Source: "..\thumbs\target\release\speedypad_thumbs.dll"; DestDir: "{app}"; Flags: ignoreversion restartreplace uninsrestartdelete
Source: "..\assets\text-document.ico"; DestDir: "{app}"; Flags: ignoreversion
; Neues Kontextmenü von Windows 11 (Sparse Package, siehe installer\sparse)
Source: "..\target\SpeedyPad-ContextMenu.msix"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\target\SpeedyPad-ContextMenu.cer"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#AppName}"; Filename: "{app}\{#AppExe}"
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\{#AppExe}"; Tasks: desktopicon

[Registry]
; ProgID für Textdateien
Root: HKA; Subkey: "Software\Classes\{#ProgId}"; ValueType: string; ValueName: ""; ValueData: "{cm:DocType}"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\{#ProgId}"; ValueType: string; ValueName: "FriendlyTypeName"; ValueData: "{cm:DocType}"
Root: HKA; Subkey: "Software\Classes\{#ProgId}\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\text-document.ico"
Root: HKA; Subkey: "Software\Classes\{#ProgId}\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#AppExe}"" ""%1"""
Root: HKA; Subkey: "Software\Classes\{#ProgId}\shell\edit\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#AppExe}"" ""%1"""
Root: HKA; Subkey: "Software\Classes\{#ProgId}\ShellEx\{#ThumbIid}"; ValueType: string; ValueName: ""; ValueData: "{#ThumbClsid}"; Tasks: thumbs

; Kontextmenü „Edit with SpeedyPad“ für alle Dateien
Root: HKA; Subkey: "Software\Classes\*\shell\SpeedyPad"; ValueType: string; ValueName: ""; ValueData: "Edit with SpeedyPad"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\*\shell\SpeedyPad"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\{#AppExe}"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\*\shell\SpeedyPad\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#AppExe}"" ""%1"""; Tasks: contextmenu

; Vorschaubilder (Thumbnail Provider)
Root: HKA; Subkey: "Software\Classes\CLSID\{#ThumbClsid}"; ValueType: string; ValueName: ""; ValueData: "SpeedyPad Vorschaubilder"; Flags: uninsdeletekey; Tasks: thumbs
Root: HKA; Subkey: "Software\Classes\CLSID\{#ThumbClsid}\InprocServer32"; ValueType: string; ValueName: ""; ValueData: "{app}\speedypad_thumbs.dll"; Tasks: thumbs
Root: HKA; Subkey: "Software\Classes\CLSID\{#ThumbClsid}\InprocServer32"; ValueType: string; ValueName: "ThreadingModel"; ValueData: "Apartment"; Tasks: thumbs
#define ThumbExt(E) 'Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\' + E + '\ShellEx\' + ThumbIid + '"; ValueType: string; ValueName: ""; ValueData: "' + ThumbClsid + '"; Flags: uninsdeletekey; Tasks: thumbs; Check: NoOtherThumbnailProvider(''' + E + ''')'
#emit ThumbExt(".txt")
#emit ThumbExt(".log")
#emit ThumbExt(".csv")
#emit ThumbExt(".tsv")
#emit ThumbExt(".xml")
#emit ThumbExt(".json")
#emit ThumbExt(".ini")
#emit ThumbExt(".cfg")
#emit ThumbExt(".md")
#emit ThumbExt(".bat")
#emit ThumbExt(".cmd")
#emit ThumbExt(".ps1")
#emit ThumbExt(".config")
#emit ThumbExt(".yml")
#emit ThumbExt(".yaml")
#emit ThumbExt(".sql")

; „Öffnen mit“ – bewusst ohne Skripte (.bat/.cmd/.ps1): ein neuer Eintrag dort lässt Windows
; beim Doppelklick nachfragen statt auszuführen. Bearbeiten geht über das Kontextmenü.
#define OpenWith(E) 'Root: HKA; Subkey: "Software\Classes\' + E + '\OpenWithProgids"; ValueType: string; ValueName: "' + ProgId + '"; ValueData: ""; Flags: uninsdeletevalue'
#emit OpenWith(".txt")
#emit OpenWith(".log")
#emit OpenWith(".csv")
#emit OpenWith(".tsv")
#emit OpenWith(".xml")
#emit OpenWith(".json")
#emit OpenWith(".ini")
#emit OpenWith(".cfg")
#emit OpenWith(".md")
; Einträge älterer Versionen bei Updates entfernen
#define NoOpenWith(E) 'Root: HKA; Subkey: "Software\Classes\' + E + '\OpenWithProgids"; ValueType: none; ValueName: "' + ProgId + '"; Flags: deletevalue'
#emit NoOpenWith(".bat")
#emit NoOpenWith(".cmd")
#emit NoOpenWith(".ps1")
Root: HKA; Subkey: "Software\Classes\Applications\{#AppExe}"; ValueType: string; ValueName: "FriendlyAppName"; ValueData: "{#AppName}"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\Applications\{#AppExe}\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#AppExe}"" ""%1"""

; Registrierung für „Standard-Apps“: bewusst nur Textformate, keine Skripte
; (.bat/.cmd mit Doppelklick sollen weiterhin ausgeführt werden – bearbeiten über das Kontextmenü)
Root: HKA; Subkey: "Software\{#AppName}"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\{#AppName}\Capabilities"; ValueType: string; ValueName: "ApplicationName"; ValueData: "{#AppName}"
Root: HKA; Subkey: "Software\{#AppName}\Capabilities"; ValueType: string; ValueName: "ApplicationDescription"; ValueData: "{cm:AppDesc}"
Root: HKA; Subkey: "Software\{#AppName}\Capabilities"; ValueType: string; ValueName: "ApplicationIcon"; ValueData: "{app}\{#AppExe},0"
#define Cap(E) 'Root: HKA; Subkey: "Software\' + AppName + '\Capabilities\FileAssociations"; ValueType: string; ValueName: "' + E + '"; ValueData: "' + ProgId + '"'
#emit Cap(".txt")
#emit Cap(".log")
#emit Cap(".csv")
#emit Cap(".xml")
#emit Cap(".json")
#emit Cap(".ini")
#emit Cap(".md")
Root: HKA; Subkey: "Software\RegisteredApplications"; ValueType: string; ValueName: "{#AppName}"; ValueData: "Software\{#AppName}\Capabilities"; Flags: uninsdeletevalue
; App Paths (Start → „SpeedyPad“, Win+R → speedypad)
Root: HKA; Subkey: "Software\Microsoft\Windows\CurrentVersion\App Paths\{#AppExe}"; ValueType: string; ValueName: ""; ValueData: "{app}\{#AppExe}"; Flags: uninsdeletekey

[Run]
Filename: "{app}\{#AppExe}"; Parameters: "--set-default"; Description: "{cm:SetDefault}"; Flags: postinstall nowait skipifsilent unchecked
Filename: "{app}\{#AppExe}"; Description: "{cm:LaunchNow}"; Flags: postinstall nowait skipifsilent

[Code]
const
  MenuPackage = 'SpeedyPad.ContextMenu';

function PowerShell(Script: String; AsOriginalUser: Boolean): Boolean;
var
  Params: String;
  Rc: Integer;
begin
  Params := '-NoProfile -NonInteractive -ExecutionPolicy Bypass -Command "' + Script + '"';
  if AsOriginalUser then
    Result := ExecAsOriginalUser('powershell.exe', Params, '', SW_HIDE, ewWaitUntilTerminated, Rc)
  else
    Result := Exec('powershell.exe', Params, '', SW_HIDE, ewWaitUntilTerminated, Rc);
  Result := Result and (Rc = 0);
  Log('PowerShell (' + IntToStr(Rc) + '): ' + Script);
end;

{ Windows 11 (Build 22000+): „Edit with SpeedyPad“ auch im neuen Kontextmenü.
  Das Paketzertifikat muss im Computer-Zertifikatspeicher liegen – daher nur mit Adminrechten. }
procedure RegisterModernMenu;
begin
  PowerShell('Get-ChildItem Cert:\LocalMachine\TrustedPeople | Where-Object { $_.Subject -eq ''CN=SpeedyPad'' } | Remove-Item; ' +
    'Import-Certificate -FilePath ''' + ExpandConstant('{app}\SpeedyPad-ContextMenu.cer') + ''' -CertStoreLocation Cert:\LocalMachine\TrustedPeople', False);
  PowerShell('Get-AppxPackage ' + MenuPackage + ' | Remove-AppxPackage; ' +
    'Add-AppxPackage -Path ''' + ExpandConstant('{app}\SpeedyPad-ContextMenu.msix') + ''' -ExternalLocation ''' + ExpandConstant('{app}') + '''', True);
end;

procedure UnregisterModernMenu(AllUsers: Boolean);
begin
  if AllUsers then
    PowerShell('Get-AppxPackage -AllUsers ' + MenuPackage + ' | Remove-AppxPackage -AllUsers', False)
  else
    PowerShell('Get-AppxPackage ' + MenuPackage + ' | Remove-AppxPackage', True);
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if (CurStep = ssPostInstall) and (GetWindowsVersion >= $0A0055F0) then
  begin
    if WizardIsTaskSelected('contextmenu') and IsAdminInstallMode then
      RegisterModernMenu
    else
      UnregisterModernMenu(False);
  end;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if (CurUninstallStep = usUninstall) and (GetWindowsVersion >= $0A0055F0) then
  begin
    if IsAdminInstallMode then
    begin
      UnregisterModernMenu(True);
      PowerShell('Get-ChildItem Cert:\LocalMachine\TrustedPeople | Where-Object { $_.Subject -eq ''CN=SpeedyPad'' } | Remove-Item', False);
    end
    else
      UnregisterModernMenu(False);
  end;
end;

function NoOtherThumbnailProvider(Ext: String): Boolean;
var
  Existing: String;
begin
  Result := True;
  if RegQueryStringValue(HKA, 'Software\Classes\SystemFileAssociations\' + Ext + '\ShellEx\{e357fccd-a995-4576-b01f-234630154e96}', '', Existing) then
    Result := (Existing = '') or (CompareText(Existing, '{8D2C4F61-3A7B-4E19-B5C2-6F0E9A1D7B34}') = 0);
end;
