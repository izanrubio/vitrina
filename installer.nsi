; Installs for the current user, over any earlier version. Folder and registry
; keys are the ones versions up to 0.4 used, so they update in place.
;   makensis -DVERSION=0.5.0 installer.nsi
Unicode true
ManifestDPIAware true
SetCompressor /SOLID lzma
RequestExecutionLevel user
!include MUI2.nsh
!include LogicLib.nsh
!include FileFunc.nsh

!define APP "Software\github\Vitrina"
!define RUN "Software\Microsoft\Windows\CurrentVersion\Run"
!define UNINSTALL "Software\Microsoft\Windows\CurrentVersion\Uninstall\Vitrina"

Name "Vitrina"
OutFile "target\Vitrina_${VERSION}_x64-setup.exe"
InstallDir "$LOCALAPPDATA\Vitrina"
InstallDirRegKey HKCU "${APP}" ""
VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "Vitrina"
VIAddVersionKey "FileDescription" "Vitrina"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "ProductVersion" "${VERSION}"

!define MUI_ICON "icons\icon.ico"
!define MUI_UNICON "icons\icon.ico"
!define MUI_FINISHPAGE_RUN "$INSTDIR\vitrina.exe"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Spanish"

LangString ALSO_DATA ${LANG_ENGLISH} "Delete your history and settings too?"
LangString ALSO_DATA ${LANG_SPANISH} "¿Borrar también tu historial y tus ajustes?"

; Windows doesn't let go of a program's file while it runs.
!macro Close
  nsExec::Exec 'taskkill /F /IM vitrina.exe'
  Pop $0
  Sleep 500
!macroend

Section
  !insertmacro Close
  SetOutPath "$INSTDIR"
  File "target\release\vitrina.exe"
  WriteUninstaller "$INSTDIR\uninstall.exe"
  CreateShortcut "$SMPROGRAMS\Vitrina.lnk" "$INSTDIR\vitrina.exe"
  WriteRegStr HKCU "${APP}" "" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL}" "DisplayName" "Vitrina"
  WriteRegStr HKCU "${UNINSTALL}" "DisplayIcon" '"$INSTDIR\vitrina.exe"'
  WriteRegStr HKCU "${UNINSTALL}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINSTALL}" "Publisher" "izanrubio"
  WriteRegStr HKCU "${UNINSTALL}" "InstallLocation" '"$INSTDIR"'
  WriteRegStr HKCU "${UNINSTALL}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegDWORD HKCU "${UNINSTALL}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL}" "NoRepair" 1
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  WriteRegDWORD HKCU "${UNINSTALL}" "EstimatedSize" $0
SectionEnd

Section "Uninstall"
  !insertmacro Close
  Delete "$INSTDIR\vitrina.exe"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\Vitrina.lnk"
  DeleteRegValue HKCU "${RUN}" "Vitrina"
  DeleteRegKey HKCU "${UNINSTALL}"
  DeleteRegKey HKCU "${APP}"
  MessageBox MB_YESNO|MB_ICONQUESTION|MB_DEFBUTTON2 "$(ALSO_DATA)" /SD IDNO IDNO done
  RMDir /r "$LOCALAPPDATA\io.github.izanrubio.vitrina"
  done:
SectionEnd
