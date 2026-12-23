; NeoLocalServer v2.1.5 — Seamless In-Place NSIS Setup (Pure Rust + GPUI)
; Upgrades overwrite ONLY neo-local-server.exe & uninstall.exe and NEVER touch www/, bin/, data/, etc/, backup/.

!include "MUI2.nsh"

!define APP_NAME "NeoLocalServer"
!define APP_VERSION "2.1.5"
!define APP_PUBLISHER "Reza Nemati (reza-nemati.ir)"
!define APP_URL "https://reza-nemati.ir"
!define APP_EXE "neo-local-server.exe"
!define UNINST_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}"

Name "${APP_NAME} ${APP_VERSION}"
OutFile "NeoLocalServer_${APP_VERSION}_x64-setup.exe"
InstallDir "C:\NeoLocalServer"
InstallDirRegKey HKCU "Software\${APP_NAME}" "InstallDir"
RequestExecutionLevel user
Unicode true
SetCompressor /SOLID lzma

!define MUI_ICON "..\assets\icons\icon.ico"
!define MUI_UNICON "..\assets\icons\icon.ico"
!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_RUN "$INSTDIR\${APP_EXE}"
!define MUI_FINISHPAGE_RUN_TEXT "Launch ${APP_NAME} now"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"

Section "NeoLocalServer Core (Required)" SecCore
  SectionIn RO

  ; Gracefully close any running instance so in-place upgrade succeeds without requiring uninstall
  nsExec::ExecToLog 'taskkill /IM "${APP_EXE}" /T /F'
  Sleep 450

  SetOutPath "$INSTDIR"

  ; Ensure default workspace folders exist without overwriting user files
  CreateDirectory "$INSTDIR\www"
  CreateDirectory "$INSTDIR\bin"
  CreateDirectory "$INSTDIR\data"
  CreateDirectory "$INSTDIR\etc"
  CreateDirectory "$INSTDIR\backup"
  CreateDirectory "$INSTDIR\tmp"

  ; Install native Pure Rust + GPUI executable & app icon
  File "..\target\release\${APP_EXE}"
  File "..\assets\icons\icon.ico"

  WriteUninstaller "$INSTDIR\uninstall.exe"

  ; Store install location & Add/Remove Programs metadata (updates cleanly in place)
  WriteRegStr HKCU "Software\${APP_NAME}" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "${UNINST_KEY}" "DisplayName" "${APP_NAME}"
  WriteRegStr HKCU "${UNINST_KEY}" "DisplayVersion" "${APP_VERSION}"
  WriteRegStr HKCU "${UNINST_KEY}" "Publisher" "${APP_PUBLISHER}"
  WriteRegStr HKCU "${UNINST_KEY}" "URLInfoAbout" "${APP_URL}"
  WriteRegStr HKCU "${UNINST_KEY}" "DisplayIcon" "$INSTDIR\${APP_EXE}"
  WriteRegStr HKCU "${UNINST_KEY}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegDWORD HKCU "${UNINST_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINST_KEY}" "NoRepair" 1

  ; Clean up stale legacy top-level shortcut (which lacked explicit icon index on older builds)
  Delete "$SMPROGRAMS\${APP_NAME}.lnk"

  ; Start Menu shortcut
  CreateDirectory "$SMPROGRAMS\${APP_NAME}"
  CreateShortCut "$SMPROGRAMS\${APP_NAME}\${APP_NAME}.lnk" "$INSTDIR\${APP_EXE}" "" "$INSTDIR\${APP_EXE}" 0
  CreateShortCut "$SMPROGRAMS\${APP_NAME}\Uninstall ${APP_NAME}.lnk" "$INSTDIR\uninstall.exe"

  ; Desktop shortcut
  CreateShortCut "$DESKTOP\${APP_NAME}.lnk" "$INSTDIR\${APP_EXE}" "" "$INSTDIR\${APP_EXE}" 0

  ; Notify Windows Shell so Explorer & Start Menu refresh cached icons immediately
  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0, i 0, i 0)'
SectionEnd

Section "Uninstall"
  nsExec::ExecToLog 'taskkill /IM "${APP_EXE}" /T /F'
  Sleep 400

  ; Remove ONLY binaries, shortcuts & stale legacy v1 AppData — keep www/, bin/, data/, backup/ safe!
  Delete "$INSTDIR\${APP_EXE}"
  Delete "$INSTDIR\icon.ico"
  Delete "$INSTDIR\uninstall.exe"
  Delete "$DESKTOP\${APP_NAME}.lnk"
  Delete "$SMPROGRAMS\${APP_NAME}.lnk"
  Delete "$SMPROGRAMS\${APP_NAME}\${APP_NAME}.lnk"
  Delete "$SMPROGRAMS\${APP_NAME}\Uninstall ${APP_NAME}.lnk"
  RMDir "$SMPROGRAMS\${APP_NAME}"
  RMDir /r "$APPDATA\${APP_NAME}"

  MessageBox MB_YESNO|MB_ICONQUESTION|MB_DEFBUTTON2 \
    "Also reset saved NeoLocalServer settings & profiles (config.json)?$\r$\n$\r$\nYour projects (www/), databases (data/), and runtimes (bin/) will NOT be deleted." \
    IDNO keep_config
    Delete "$INSTDIR\etc\config.json"
    Delete "$INSTDIR\etc\config.json.bak*"
  keep_config:

  DeleteRegKey HKCU "${UNINST_KEY}"
  DeleteRegKey HKCU "Software\${APP_NAME}"
SectionEnd
