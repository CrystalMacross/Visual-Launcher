; Sentinel-Installer (NSIS 3). Bauen:
;   makensis -DVERSION=0.1.0 -DGUI_EXE=pfad\Sentinel.exe -DCLI_EXE=pfad\sentinel-cli.exe -DOUTFILE=Sentinel-Setup.exe sentinel.nsi
Unicode true
!include "MUI2.nsh"
!include "x64.nsh"

!ifndef VERSION
  !define VERSION "0.0.0"
!endif
!ifndef OUTFILE
  !define OUTFILE "Sentinel-Setup.exe"
!endif

Name "Sentinel ${VERSION}"
OutFile "${OUTFILE}"
InstallDir "$PROGRAMFILES64\Sentinel"
InstallDirRegKey HKLM "Software\Sentinel" "InstallDir"
RequestExecutionLevel admin
SetCompressor /SOLID lzma
VIProductVersion "${VERSION}.0"
VIAddVersionKey /LANG=1031 "ProductName" "Sentinel"
VIAddVersionKey /LANG=1031 "FileDescription" "Sentinel Antivirus-Prototyp (Installer)"
VIAddVersionKey /LANG=1031 "FileVersion" "${VERSION}"

!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_RUN "$INSTDIR\Sentinel.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Sentinel jetzt starten"
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "German"

Section "Sentinel" SecMain
  SectionIn RO
  ${IfNot} ${RunningX64}
    MessageBox MB_ICONSTOP "Sentinel benötigt ein 64-Bit-Windows."
    Abort
  ${EndIf}
  SetOutPath "$INSTDIR"
  File "${GUI_EXE}"
  File "${CLI_EXE}"
  WriteUninstaller "$INSTDIR\Uninstall.exe"

  CreateDirectory "$SMPROGRAMS\Sentinel"
  CreateShortcut "$SMPROGRAMS\Sentinel\Sentinel.lnk" "$INSTDIR\Sentinel.exe"
  CreateShortcut "$SMPROGRAMS\Sentinel\Sentinel deinstallieren.lnk" "$INSTDIR\Uninstall.exe"

  WriteRegStr HKLM "Software\Sentinel" "InstallDir" "$INSTDIR"
  !define UNKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\Sentinel"
  WriteRegStr HKLM "${UNKEY}" "DisplayName" "Sentinel"
  WriteRegStr HKLM "${UNKEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKLM "${UNKEY}" "Publisher" "Sentinel"
  WriteRegStr HKLM "${UNKEY}" "DisplayIcon" "$INSTDIR\Sentinel.exe"
  WriteRegStr HKLM "${UNKEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKLM "${UNKEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKLM "${UNKEY}" "QuietUninstallString" '"$INSTDIR\Uninstall.exe" /S'
  WriteRegDWORD HKLM "${UNKEY}" "NoModify" 1
  WriteRegDWORD HKLM "${UNKEY}" "NoRepair" 1
  SectionGetSize ${SecMain} $0
  WriteRegDWORD HKLM "${UNKEY}" "EstimatedSize" $0
SectionEnd

Section "Uninstall"
  ; Laufende Instanzen verhindern das Löschen
  nsExec::Exec 'taskkill /F /IM Sentinel.exe'
  Sleep 500
  Delete "$INSTDIR\Sentinel.exe"
  Delete "$INSTDIR\sentinel-cli.exe"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\Sentinel\*.lnk"
  RMDir "$SMPROGRAMS\Sentinel"
  DeleteRegKey HKLM "${UNKEY}"
  DeleteRegKey HKLM "Software\Sentinel"
  ; Benutzerdaten (Einstellungen, Quarantäne, Protokoll) nur auf Nachfrage löschen
  IfSilent +3
  MessageBox MB_YESNO|MB_ICONQUESTION "Auch Einstellungen, Quarantäne und Protokoll löschen?$\n($LOCALAPPDATA\Sentinel)" IDNO +2
  RMDir /r "$LOCALAPPDATA\Sentinel"
SectionEnd
