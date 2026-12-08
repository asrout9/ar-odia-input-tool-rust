; NSIS installer script for AR Odia Input Tool (Windows x64 + TSF IME)
; Invoked by scripts/build_windows.ps1 with /DSTAGE_DIR=... /DOUT_FILE=... /DICON_FILE=...

!include "MUI2.nsh"
!include "FileFunc.nsh"

!ifndef APP_NAME
  !define APP_NAME "AR Odia Input Tool"
!endif
!ifndef APP_VERSION
  !define APP_VERSION "1.0.0"
!endif
!ifndef APP_PUBLISHER
  !define APP_PUBLISHER "AR Contributors"
!endif
!ifndef EXE_NAME
  !define EXE_NAME "ar_odia_app.exe"
!endif
!ifndef STAGE_DIR
  !error "STAGE_DIR must be defined"
!endif
!ifndef OUT_FILE
  !error "OUT_FILE must be defined"
!endif
!ifndef ICON_FILE
  !error "ICON_FILE must be defined"
!endif

Name "${APP_NAME} ${APP_VERSION}"
OutFile "${OUT_FILE}"
InstallDir "$PROGRAMFILES64\AR Odia Input Tool"
InstallDirRegKey HKLM "Software\AR Odia Input Tool" "InstallDir"
RequestExecutionLevel admin
Unicode True
SetCompressor /SOLID lzma

!define MUI_ABORTWARNING
!define MUI_ICON "${ICON_FILE}"
!define MUI_UNICON "${ICON_FILE}"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\${EXE_NAME}"
!define MUI_FINISHPAGE_RUN_TEXT "Launch ${APP_NAME}"
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"

Section "${APP_NAME} (Desktop App & Engine)" SecApp
  SectionIn RO
  SetRegView 64
  SetOutPath "$INSTDIR"
  File /r "${STAGE_DIR}\*.*"

  WriteRegStr HKLM "Software\AR Odia Input Tool" "InstallDir" "$INSTDIR"
  WriteUninstaller "$INSTDIR\Uninstall.exe"

  ; Start Menu shortcuts
  CreateDirectory "$SMPROGRAMS\${APP_NAME}"
  CreateShortcut "$SMPROGRAMS\${APP_NAME}\${APP_NAME}.lnk" "$INSTDIR\${EXE_NAME}" "" "$INSTDIR\${EXE_NAME}" 0
  CreateShortcut "$SMPROGRAMS\${APP_NAME}\Uninstall ${APP_NAME}.lnk" "$INSTDIR\Uninstall.exe"

  ; Add/Remove Programs entry
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  IntFmt $0 "0x%08X" $0
  !define UNINST_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\AROdiaInputTool"
  WriteRegStr HKLM "${UNINST_KEY}" "DisplayName" "${APP_NAME}"
  WriteRegStr HKLM "${UNINST_KEY}" "DisplayVersion" "${APP_VERSION}"
  WriteRegStr HKLM "${UNINST_KEY}" "Publisher" "${APP_PUBLISHER}"
  WriteRegStr HKLM "${UNINST_KEY}" "DisplayIcon" "$INSTDIR\${EXE_NAME}"
  WriteRegStr HKLM "${UNINST_KEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKLM "${UNINST_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegDWORD HKLM "${UNINST_KEY}" "NoModify" 1
  WriteRegDWORD HKLM "${UNINST_KEY}" "NoRepair" 1
  WriteRegDWORD HKLM "${UNINST_KEY}" "EstimatedSize" "$0"
SectionEnd

Section "Register Windows Text Services Framework (TSF) Input Method" SecTSF
  IfFileExists "$INSTDIR\ar_odia_tsf.dll" 0 +2
    ExecWait '"$SYSDIR\regsvr32.exe" /s "$INSTDIR\ar_odia_tsf.dll"'
  IfFileExists "$INSTDIR\ar_odia_tsf32.dll" 0 +3
    IfFileExists "$WINDIR\SysWOW64\regsvr32.exe" 0 +2
      ExecWait '"$WINDIR\SysWOW64\regsvr32.exe" /s "$INSTDIR\ar_odia_tsf32.dll"'
SectionEnd

Section "Create a desktop shortcut" SecDesktop
  CreateShortcut "$DESKTOP\${APP_NAME}.lnk" "$INSTDIR\${EXE_NAME}" "" "$INSTDIR\${EXE_NAME}" 0
SectionEnd

LangString DESC_SecApp ${LANG_ENGLISH} "Installs the AR Odia Input Tool desktop application, CLI utility, TSF DLL, and Odia phonetic dictionary bundle."
LangString DESC_SecTSF ${LANG_ENGLISH} "Registers the system-wide Windows TSF Input Method so you can type Odia in any Windows app using Win + Space."
LangString DESC_SecDesktop ${LANG_ENGLISH} "Creates a shortcut to AR Odia Input Tool on your Desktop."

!insertmacro MUI_FUNCTION_DESCRIPTION_BEGIN
  !insertmacro MUI_DESCRIPTION_TEXT ${SecApp} $(DESC_SecApp)
  !insertmacro MUI_DESCRIPTION_TEXT ${SecTSF} $(DESC_SecTSF)
  !insertmacro MUI_DESCRIPTION_TEXT ${SecDesktop} $(DESC_SecDesktop)
!insertmacro MUI_FUNCTION_DESCRIPTION_END

Section "Uninstall"
  SetRegView 64

  IfFileExists "$INSTDIR\ar_odia_tsf.dll" 0 +2
    ExecWait '"$SYSDIR\regsvr32.exe" /u /s "$INSTDIR\ar_odia_tsf.dll"'
  IfFileExists "$INSTDIR\ar_odia_tsf32.dll" 0 +3
    IfFileExists "$WINDIR\SysWOW64\regsvr32.exe" 0 +2
      ExecWait '"$WINDIR\SysWOW64\regsvr32.exe" /u /s "$INSTDIR\ar_odia_tsf32.dll"'

  Delete "$DESKTOP\${APP_NAME}.lnk"
  Delete "$SMPROGRAMS\${APP_NAME}\${APP_NAME}.lnk"
  Delete "$SMPROGRAMS\${APP_NAME}\Uninstall ${APP_NAME}.lnk"
  RMDir "$SMPROGRAMS\${APP_NAME}"

  RMDir /r "$INSTDIR"

  DeleteRegKey HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\AROdiaInputTool"
  DeleteRegKey HKLM "Software\AR Odia Input Tool"
SectionEnd
