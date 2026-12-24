; NeoLocalServer v2.1.8 — Seamless In-Place NSIS Setup (Pure Rust + GPUI)
; Upgrades overwrite ONLY neo-local-server.exe & uninstall.exe and NEVER touch www/, bin/, data/, etc/, backup/.

!include "MUI2.nsh"

!define APP_NAME "NeoLocalServer"
!define APP_VERSION "2.1.8"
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
!define MUI_PAGE_CUSTOMFUNCTION_LEAVE VerifyInstallDir
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"

; Sets $0 = "1" if $1 is inside (or equal to) protected base dir $2 (case-insensitive)
Function CheckProtectedPrefix
  StrCpy $0 "0"
  StrCmp $2 "" done
  StrCmp $1 $2 is_match
  StrCpy $R1 "$2\"
  StrLen $R2 $R1
  StrCpy $R3 $1 $R2
  StrCmp $R3 $R1 is_match
  Goto done
is_match:
  StrCpy $0 "1"
done:
FunctionEnd

; Sets $0 = "1" if $INSTDIR is under Program Files or Windows (where non-admin writes & dev servers fail)
Function IsProtectedInstallDir
  Push $1
  Push $2
  Push $R1
  Push $R2
  Push $R3
  StrCpy $1 $INSTDIR

  ; Strip trailing backslash when comparing non-root paths
  StrLen $R1 $1
  IntCmp $R1 3 check_bases check_bases
  StrCpy $R2 $1 1 -1
  StrCmp $R2 "\" 0 check_bases
  StrCpy $1 $1 -1

check_bases:
  StrCpy $2 $PROGRAMFILES64
  Call CheckProtectedPrefix
  StrCmp $0 "1" finish

  StrCpy $2 $PROGRAMFILES32
  Call CheckProtectedPrefix
  StrCmp $0 "1" finish

  StrCpy $2 $PROGRAMFILES
  Call CheckProtectedPrefix
  StrCmp $0 "1" finish

  StrCpy $2 $WINDIR
  Call CheckProtectedPrefix
finish:
  Pop $R3
  Pop $R2
  Pop $R1
  Pop $2
  Pop $1
FunctionEnd

; Auto-reset legacy/stale protected InstallDir (e.g. C:\Program Files\NeoLocalServer) before pages show
Function .onInit
  Call IsProtectedInstallDir
  StrCmp $0 "1" 0 init_done
  StrCpy $INSTDIR "C:\NeoLocalServer"
init_done:
FunctionEnd

; Block protected paths chosen manually on the Directory page, reset to C:\NeoLocalServer, and explain why
Function VerifyInstallDir
  Call IsProtectedInstallDir
  StrCmp $0 "1" 0 verify_ok
  StrCpy $INSTDIR "C:\NeoLocalServer"
  IfSilent verify_ok
  SendMessage $mui.DirectoryPage.Directory ${WM_SETTEXT} 0 "STR:$INSTDIR"
  MessageBox MB_OK|MB_ICONEXCLAMATION \
    "NeoLocalServer cannot be installed inside Program Files or Windows because Apache, MariaDB, PHP, www/, and data/ require normal read/write access without Administrator/UAC issues.$\r$\n$\r$\nThe install location has been reset to C:\NeoLocalServer. Click Next to continue."
  Abort
verify_ok:
FunctionEnd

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
