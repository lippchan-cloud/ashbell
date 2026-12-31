Unicode true
RequestExecutionLevel user
!include "MUI2.nsh"
Name "灰烬之钟 · Ashbell"
OutFile "../dist/Ashbell-2.0.0-Windows-x64-Setup.exe"
InstallDir "$LOCALAPPDATA\Programs\Ashbell"
InstallDirRegKey HKCU "Software\Ashbell" "InstallPath"
SetCompressor /SOLID lzma
SetCompressorDictSize 16
!define MUI_ICON "ashbell.ico"
!define MUI_UNICON "ashbell.ico"
!define MUI_ABORTWARNING
!define MUI_WELCOMEPAGE_TITLE "欢迎安装《灰烬之钟》"
!define MUI_WELCOMEPAGE_TEXT "一场横跨二十幕的中世纪冒险。$\r$\n$\r$\n可离线游玩，也可登录同步进度。安装程序将为当前用户创建开始菜单和桌面快捷方式。$\r$\n$\r$\n更新前请先退出游戏。卸载会保留本地存档。"
!define MUI_FINISHPAGE_RUN "$INSTDIR\Ashbell.exe"
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "SimpChinese"
VIProductVersion "2.0.0.0"
VIAddVersionKey "ProductName" "灰烬之钟 · Ashbell"
VIAddVersionKey "FileDescription" "Ashbell 安装程序"
VIAddVersionKey "FileVersion" "2.0.0"
VIAddVersionKey "LegalCopyright" "Ashbell"
Section
  SetShellVarContext current
  SetOutPath "$INSTDIR"
  File /oname=Ashbell.exe "../target/x86_64-pc-windows-gnullvm/release/ashbell.exe"
  File /oname=Ashbell-Font-License.txt "../assets/OFL.txt"
  File /oname=Ashbell-Notices.txt "../docs/NOTICES.txt"
  WriteUninstaller "$INSTDIR\Uninstall-Ashbell.exe"
  CreateShortCut "$DESKTOP\灰烬之钟.lnk" "$INSTDIR\Ashbell.exe"
  CreateShortCut "$SMPROGRAMS\灰烬之钟.lnk" "$INSTDIR\Ashbell.exe"
  WriteRegStr HKCU "Software\Ashbell" "InstallPath" "$INSTDIR"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Ashbell" "DisplayName" "灰烬之钟 · Ashbell"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Ashbell" "DisplayVersion" "2.0.0"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Ashbell" "DisplayIcon" "$INSTDIR\Ashbell.exe"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Ashbell" "UninstallString" '"$INSTDIR\Uninstall-Ashbell.exe"'
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Ashbell" "NoModify" 1
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Ashbell" "NoRepair" 1
SectionEnd
Section "Uninstall"
  SetShellVarContext current
  Delete "$DESKTOP\灰烬之钟.lnk"
  Delete "$SMPROGRAMS\灰烬之钟.lnk"
  Delete "$INSTDIR\Ashbell.exe"
  Delete "$INSTDIR\Ashbell-Font-License.txt"
  Delete "$INSTDIR\Ashbell-Notices.txt"
  Delete "$INSTDIR\Uninstall-Ashbell.exe"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Ashbell"
  DeleteRegKey HKCU "Software\Ashbell"
  RMDir "$INSTDIR"
SectionEnd
