; Installs DABoxide for the current user. No administrator rights are needed.
; makensis -DVERSION=1.2.3 installer.nsi
Unicode true
!include MUI2.nsh
!include FileFunc.nsh

!define ID "io.github.carp3.DABoxide"
!define UNINSTALL "Software\Microsoft\Windows\CurrentVersion\Uninstall\DABoxide"

Name "DABoxide"
OutFile "..\..\dist\DABoxide-${VERSION}-windows-x64-setup.exe"
RequestExecutionLevel user
InstallDir "$LOCALAPPDATA\Programs\DABoxide"
InstallDirRegKey HKCU "Software\DABoxide" "Folder"
SetCompressor /SOLID lzma
ManifestDPIAware true
BrandingText " "
VIProductVersion "${VERSION}.0"
VIAddVersionKey /LANG=0 "ProductName" "DABoxide"
VIAddVersionKey /LANG=0 "FileDescription" "DABoxide Setup"
VIAddVersionKey /LANG=0 "FileVersion" "${VERSION}"
VIAddVersionKey /LANG=0 "ProductVersion" "${VERSION}"
VIAddVersionKey /LANG=0 "LegalCopyright" "© 2026 Pedram Azimaei"

!define MUI_ICON "..\icons\DABoxide.ico"
!define MUI_UNICON "..\icons\DABoxide.ico"
!define MUI_FINISHPAGE_RUN "$INSTDIR\DABoxide.exe"

; Nobody needs to answer questions: install, then open.
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

; The first one is used for all other languages.
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "German"
!insertmacro MUI_LANGUAGE "French"
!insertmacro MUI_LANGUAGE "Italian"
!insertmacro MUI_LANGUAGE "Dutch"
!insertmacro MUI_LANGUAGE "Spanish"
!insertmacro MUI_LANGUAGE "Danish"
!insertmacro MUI_LANGUAGE "Swedish"
!insertmacro MUI_LANGUAGE "Norwegian"
!insertmacro MUI_LANGUAGE "Polish"
!insertmacro MUI_LANGUAGE "Czech"
!insertmacro MUI_LANGUAGE "Slovenian"
!insertmacro MUI_LANGUAGE "Croatian"
!insertmacro MUI_LANGUAGE "Greek"
!insertmacro MUI_LANGUAGE "Estonian"
!insertmacro MUI_LANGUAGE "Luxembourgish"
!insertmacro MUI_LANGUAGE "Ukrainian"
!insertmacro MUI_LANGUAGE "Turkish"
!insertmacro MUI_LANGUAGE "Arabic"
!insertmacro MUI_LANGUAGE "Farsi"
!insertmacro MUI_LANGUAGE "Korean"

; Asks a running copy to quit, and waits up to ten seconds.
!macro CLOSE_APP
    StrCpy $1 0
    ${Do}
        FindWindow $0 "DABoxide messages"
        ${If} $0 = 0
        ${OrIf} $1 >= 20
            ${ExitDo}
        ${EndIf}
        SendMessage $0 ${WM_CLOSE} 0 0 /TIMEOUT=2000
        Sleep 500
        IntOp $1 $1 + 1
    ${Loop}
!macroend

Section
    !insertmacro CLOSE_APP
    Sleep 500
    ; Leaves nothing of an older version behind.
    RMDir /r "$INSTDIR"
    SetOutPath "$INSTDIR"
    File /r "..\..\dist\stage\app\*"
    WriteUninstaller "$INSTDIR\uninstall.exe"
    CreateShortcut "$SMPROGRAMS\DABoxide.lnk" "$INSTDIR\DABoxide.exe"

    WriteRegStr HKCU "Software\DABoxide" "Folder" "$INSTDIR"
    ; The name and icon in Windows' media controls.
    WriteRegStr HKCU "Software\Classes\AppUserModelId\${ID}" "DisplayName" "DABoxide"
    WriteRegStr HKCU "Software\Classes\AppUserModelId\${ID}" "IconUri" "$INSTDIR\DABoxide.exe"

    WriteRegStr HKCU "${UNINSTALL}" "DisplayName" "DABoxide"
    WriteRegStr HKCU "${UNINSTALL}" "DisplayVersion" "${VERSION}"
    WriteRegStr HKCU "${UNINSTALL}" "DisplayIcon" "$INSTDIR\DABoxide.exe"
    WriteRegStr HKCU "${UNINSTALL}" "Publisher" "Pedram Azimaei"
    WriteRegStr HKCU "${UNINSTALL}" "URLInfoAbout" "https://github.com/carp3/DABoxide"
    WriteRegStr HKCU "${UNINSTALL}" "UninstallString" '"$INSTDIR\uninstall.exe"'
    WriteRegStr HKCU "${UNINSTALL}" "QuietUninstallString" '"$INSTDIR\uninstall.exe" /S'
    WriteRegDWORD HKCU "${UNINSTALL}" "NoModify" 1
    WriteRegDWORD HKCU "${UNINSTALL}" "NoRepair" 1
    ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
    WriteRegDWORD HKCU "${UNINSTALL}" "EstimatedSize" $0
SectionEnd

; Stations and settings stay, in case DABoxide is installed again.
Section Uninstall
    !insertmacro CLOSE_APP
    Sleep 500
    Delete "$SMPROGRAMS\DABoxide.lnk"
    RMDir /r "$INSTDIR"
    DeleteRegKey HKCU "${UNINSTALL}"
    DeleteRegKey HKCU "Software\Classes\AppUserModelId\${ID}"
    DeleteRegKey HKCU "Software\DABoxide"
SectionEnd
