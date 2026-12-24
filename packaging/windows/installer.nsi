; Installs DABoxide for the current user. No administrator rights are needed.
; makensis -DVERSION=1.2.3 installer.nsi
Unicode true
!include MUI2.nsh
!include FileFunc.nsh
!include LogicLib.nsh
!include nsDialogs.nsh

!define ID "io.github.carp3.DABoxide"
; Another name makes an installer to try out, which leaves an installed DABoxide alone.
!ifndef NAME
    !define NAME "DABoxide"
!endif
!define UNINSTALL "Software\Microsoft\Windows\CurrentVersion\Uninstall\${NAME}"

Name "${NAME}"
OutFile "..\..\dist\${NAME}-${VERSION}-windows-x64-setup.exe"
RequestExecutionLevel user
InstallDir "$LOCALAPPDATA\Programs\${NAME}"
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
!define MUI_HEADERIMAGE
!define MUI_HEADERIMAGE_RIGHT
!define MUI_HEADERIMAGE_BITMAP "..\icons\setup-header-100.bmp"
!define MUI_HEADERIMAGE_BITMAP_STRETCH NoStretchNoCrop
!define MUI_HEADERIMAGE_UNBITMAP "..\icons\setup-header-100.bmp"
!define MUI_HEADERIMAGE_UNBITMAP_STRETCH NoStretchNoCrop
!define MUI_CUSTOMFUNCTION_GUIINIT SharpPictures
!define MUI_CUSTOMFUNCTION_UNGUIINIT un.SharpPictures
!define MUI_WELCOMEFINISHPAGE_BITMAP "..\icons\setup-side-100.bmp"
!define MUI_WELCOMEFINISHPAGE_BITMAP_STRETCH AspectFitHeight
!define MUI_ABORTWARNING

; The version that is installed now and its folder, or nothing.
Var Old
Var OldFolder
Var Choice

; A new installation: welcome, folder. An installed one: what to do.
!define MUI_PAGE_CUSTOMFUNCTION_PRE SkipIfInstalled
!define MUI_WELCOMEPAGE_TEXT "$(ABOUT)$\r$\n$\r$\n$_CLICK"
!insertmacro MUI_PAGE_WELCOME
Page custom ChoicePage ChoiceLeave
!define MUI_PAGE_CUSTOMFUNCTION_PRE SkipIfInstalled
!define MUI_PAGE_CUSTOMFUNCTION_LEAVE FolderLeave
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\DABoxide.exe"
!define MUI_FINISHPAGE_SHOWREADME ""
!define MUI_FINISHPAGE_SHOWREADME_TEXT "$(DESKTOP)"
!define MUI_FINISHPAGE_SHOWREADME_FUNCTION DesktopIcon
!define MUI_FINISHPAGE_SHOWREADME_NOTCHECKED
!insertmacro MUI_PAGE_FINISH

; The usual page, plus a question. The name makes NSIS bring its texts.
!define MUI_UNCONFIRMPAGE
UninstPage custom un.ConfirmPage un.ConfirmLeave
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
!include texts.nsh

; Stretched pictures look bad, so there is one for each usual screen scaling.
!macro SHARP_PICTURES un KIND
Function ${un}SharpPictures
    System::Call 'user32::GetDC(p 0) p .r0'
    System::Call 'gdi32::GetDeviceCaps(p r0, i 88) i .r1'
    System::Call 'user32::ReleaseDC(p 0, p r0)'
    !insertmacro PICTURES 108 125
    !insertmacro PICTURES 132 150
    !insertmacro PICTURES 168 200
    ${If} $1 > 108
        !insertmacro MUI_HEADERIMAGE_INITHELPER_LOADIMAGE "${KIND}" "" 1046 "$PLUGINSDIR\modern-header.bmp"
    ${EndIf}
FunctionEnd
!macroend
!macro PICTURES DPI SCALE
    ${If} $1 > ${DPI}
        File "/oname=$PLUGINSDIR\modern-header.bmp" "..\icons\setup-header-${SCALE}.bmp"
        File "/oname=$PLUGINSDIR\modern-wizard.bmp" "..\icons\setup-side-${SCALE}.bmp"
    ${EndIf}
!macroend
!insertmacro SHARP_PICTURES "" ""
!insertmacro SHARP_PICTURES "un." "UN"

; Asks before it closes a running copy. Without windows (/S), it is closed right away.
!macro CLOSE_APP un
Function ${un}CloseApp
    FindWindow $0 "DABoxide messages"
    ${If} $0 = 0
        Return
    ${EndIf}
    MessageBox MB_OKCANCEL|MB_ICONQUESTION "$(RUNNING)" /SD IDOK IDOK close
    Abort
close:
    System::Call 'user32::GetWindowThreadProcessId(p r0, *i .r1)'
    System::Call 'kernel32::OpenProcess(i 0x100000, i 0, i r1) p .r2'
    SendMessage $0 ${WM_CLOSE} 0 0 /TIMEOUT=2000
    System::Call 'kernel32::WaitForSingleObject(p r2, i 10000) i .r3'
    System::Call 'kernel32::CloseHandle(p r2)'
    ; Its helper for the stick ends a moment later.
    Sleep 500
    ${If} $3 <> 0
        ${If} ${Silent}
            SetErrorLevel 2
            Quit
        ${EndIf}
        Call ${un}CloseApp
    ${EndIf}
FunctionEnd
!macroend
!insertmacro CLOSE_APP ""
!insertmacro CLOSE_APP "un."

Function .onInit
    !ifdef LANGUAGE
        StrCpy $LANGUAGE ${LANGUAGE} ; to try one out
    !endif
    ReadRegStr $OldFolder HKCU "Software\${NAME}" "Folder"
    ReadRegStr $Old HKCU "${UNINSTALL}" "DisplayVersion"
    ${If} $Old == ""
    ${OrIf} $OldFolder == ""
    ${OrIfNot} ${FileExists} "$OldFolder\uninstall.exe"
        StrCpy $Old ""
    ${ElseIf} $INSTDIR == "$LOCALAPPDATA\Programs\${NAME}"
        StrCpy $INSTDIR $OldFolder
    ${EndIf}
FunctionEnd

Function SkipIfInstalled
    ${If} $Old != ""
        Abort
    ${EndIf}
FunctionEnd

Function ChoicePage
    ${If} $Old == ""
        Abort
    ${EndIf}
    !insertmacro MUI_HEADER_TEXT "$(THERE)" "$(QUESTION)"
    nsDialogs::Create 1018
    Pop $0
    nsDialogs::SetRTL $(^RTL)
    ${NSD_CreateLabel} 0 0 100% 12u "$(HAVE)"
    Pop $0
    ${NSD_CreateFirstRadioButton} 0 24u 100% 12u "$(UPDATE)"
    Pop $1
    ${NSD_CreateLabel} 5% 38u 90% 20u "$(KEPT)"
    Pop $0
    ${NSD_CreateAdditionalRadioButton} 0 64u 100% 12u "$(REMOVE)"
    Pop $Choice
    ${NSD_Check} $1
    ${NSD_SetFocus} $1
    EnableWindow $mui.Button.Back 0 ; this is the first page
    nsDialogs::Show
FunctionEnd

Function ChoiceLeave
    ${NSD_GetState} $Choice $0
    ${If} $0 = ${BST_CHECKED}
        Exec '"$OldFolder\uninstall.exe"'
        Quit
    ${EndIf}
    Call CloseApp
FunctionEnd

Function FolderLeave
    ; Never mixes with other files: next to those, DABoxide gets a folder of its own.
    ${DirState} "$INSTDIR" $0
    ${If} $0 = 1
        ; The page takes the folder from its text box.
        ${NSD_SetText} $mui.DirectoryPage.Directory "$INSTDIR\${NAME}"
    ${EndIf}
    ClearErrors
    CreateDirectory "$INSTDIR"
    FileOpen $0 "$INSTDIR\test" w
    ${If} ${Errors}
        MessageBox MB_OK|MB_ICONEXCLAMATION "$(FOLDER)"
        Abort
    ${EndIf}
    FileClose $0
    Delete "$INSTDIR\test"
    RMDir "$INSTDIR"
    Call CloseApp
FunctionEnd

Function DesktopIcon
    CreateShortcut "$DESKTOP\${NAME}.lnk" "$INSTDIR\DABoxide.exe"
FunctionEnd

Section
    Call CloseApp
    ; The installed version removes itself, but leaves the icon on the desktop.
    ${If} $Old != ""
        ExecWait '"$OldFolder\uninstall.exe" /S /UPDATE _?=$OldFolder'
        Delete "$OldFolder\uninstall.exe"
        RMDir "$OldFolder"
    ${EndIf}
    SetOutPath "$INSTDIR"
    File /r "..\..\dist\stage\app\*"
    WriteUninstaller "$INSTDIR\uninstall.exe"
    CreateShortcut "$SMPROGRAMS\${NAME}.lnk" "$INSTDIR\DABoxide.exe"
    ${If} ${FileExists} "$DESKTOP\${NAME}.lnk"
        Call DesktopIcon
    ${EndIf}

    WriteRegStr HKCU "Software\${NAME}" "Folder" "$INSTDIR"

    WriteRegStr HKCU "${UNINSTALL}" "DisplayName" "${NAME}"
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

Var Data

Function un.ConfirmPage
    !insertmacro MUI_HEADER_TEXT "$(MUI_UNTEXT_CONFIRM_TITLE)" "$(MUI_UNTEXT_CONFIRM_SUBTITLE)"
    nsDialogs::Create 1018
    Pop $0
    nsDialogs::SetRTL $(^RTL)
    ${NSD_CreateLabel} 0 0 100% 24u "$(^UninstallingText)"
    Pop $0
    ${NSD_CreateLabel} 0 30u 100% 24u "$INSTDIR"
    Pop $0
    ${NSD_CreateCheckbox} 0 60u 100% 12u "$(DATA)"
    Pop $Data
    nsDialogs::Show
FunctionEnd

Function un.ConfirmLeave
    ${NSD_GetState} $Data $Data
    Call un.CloseApp
FunctionEnd

Section Uninstall
    Call un.CloseApp
    ; Only what was installed, never other files in the folder.
    !include "..\..\dist\stage\files.nsh"
    Delete "$INSTDIR\uninstall.exe"
    RMDir "$INSTDIR"
    Delete "$SMPROGRAMS\${NAME}.lnk"
    ${GetParameters} $0
    ClearErrors
    ${GetOptions} $0 "/UPDATE" $1
    ${If} ${Errors}
        Delete "$DESKTOP\${NAME}.lnk"
    ${EndIf}
    DeleteRegKey HKCU "${UNINSTALL}"
    ; The app does this itself, unless it was stopped by force.
    DeleteRegKey HKCU "Software\Classes\AppUserModelId\${ID}"
    DeleteRegKey HKCU "Software\${NAME}"
    ${If} $Data = ${BST_CHECKED}
        RMDir /r "$APPDATA\${NAME}\data"
        RMDir "$APPDATA\${NAME}"
    ${EndIf}
SectionEnd
