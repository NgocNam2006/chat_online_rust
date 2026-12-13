!include "MUI2.nsh"

Name "Chat Online Rust v3.3-rust"
OutFile "Chat-Online-Rust-v3.3-rust-Setup.exe"
Unicode True
InstallDir "$LOCALAPPDATA\ChatOnlineRust"
InstallDirRegKey HKCU "Software\ChatOnlineRust" "Install_Dir"
RequestExecutionLevel user

!define MUI_ABORTWARNING
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\ChatOnlineRust.exe"
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"

Section "Chat Online Rust (Native WinUI 3)" SecMain
  SetOutPath "$INSTDIR"
  File /r "publish\*.*"

  WriteRegStr HKCU "Software\ChatOnlineRust" "Install_Dir" "$INSTDIR"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\ChatOnlineRust" "DisplayName" "Chat Online Rust v3.3-rust"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\ChatOnlineRust" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\ChatOnlineRust" "DisplayVersion" "3.3.0"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\ChatOnlineRust" "Publisher" "Chat Online"
  WriteUninstaller "$INSTDIR\uninstall.exe"

  CreateDirectory "$SMPROGRAMS\Chat Online Rust"
  CreateShortcut "$SMPROGRAMS\Chat Online Rust\Chat Online Rust.lnk" "$INSTDIR\ChatOnlineRust.exe"
  CreateShortcut "$SMPROGRAMS\Chat Online Rust\Uninstall.lnk" "$INSTDIR\uninstall.exe"
  CreateShortcut "$DESKTOP\Chat Online Rust.lnk" "$INSTDIR\ChatOnlineRust.exe"
SectionEnd

Section "Uninstall"
  Delete "$DESKTOP\Chat Online Rust.lnk"
  RMDir /r "$SMPROGRAMS\Chat Online Rust"
  RMDir /r "$INSTDIR"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\ChatOnlineRust"
  DeleteRegKey HKCU "Software\ChatOnlineRust"
SectionEnd
