; Compile with NSIS 3, UTF-8. Relative inputs are resolved from this script.
Unicode true
RequestExecutionLevel user
ManifestDPIAware true
SetCompressor /SOLID lzma
SetDateSave off

!include "MUI2.nsh"
!include "LogicLib.nsh"
!include "Sections.nsh"

!define VERSION "0.1.0"
!define /ifndef GAME_EXE "..\..\target\release\deathrace.exe"
!define /ifndef OUTPUT "..\..\dist\Deathrace-${VERSION}-windows-x86_64.exe"
!define /ifndef ICON "..\..\assets\art\icon.ico"
!define /ifndef WELCOME "..\..\assets\art\welcome.bmp"
!define /ifndef HEADER "..\..\assets\art\header.bmp"
!define APP_KEY "Software\Deathrace\Installer"
!define ARP_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\Deathrace"
!define LINK "$SMPROGRAMS\Deathrace.lnk"

Name "Deathrace"
OutFile "${OUTPUT}"
InstallDir "$LOCALAPPDATA\Programs\Deathrace"
InstallDirRegKey HKCU "${APP_KEY}" "Location"
VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "Deathrace"
VIAddVersionKey "FileDescription" "Deathrace Setup"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "Deathrace"

!define MUI_ICON "${ICON}"
!define MUI_UNICON "${ICON}"
!define MUI_WELCOMEFINISHPAGE_BITMAP "${WELCOME}"
!define MUI_UNWELCOMEFINISHPAGE_BITMAP "${WELCOME}"
!define MUI_HEADERIMAGE
!define MUI_HEADERIMAGE_BITMAP "${HEADER}"
!define MUI_HEADERIMAGE_UNBITMAP "${HEADER}"
!define MUI_LANGDLL_REGISTRY_ROOT HKCU
!define MUI_LANGDLL_REGISTRY_KEY "${APP_KEY}"
!define MUI_LANGDLL_REGISTRY_VALUENAME "Language"
!define MUI_LANGDLL_ALWAYSSHOW
!define MUI_ABORTWARNING

!define MUI_WELCOMEPAGE_TEXT "$(WelcomeText)"
!insertmacro MUI_PAGE_WELCOME
!define MUI_COMPONENTSPAGE_NODESC
!insertmacro MUI_PAGE_COMPONENTS
!define MUI_PAGE_CUSTOMFUNCTION_PRE DirectoryPre
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\deathrace.exe"
!define MUI_FINISHPAGE_RUN_NOTCHECKED
!insertmacro MUI_PAGE_FINISH

!define MUI_WELCOMEPAGE_TEXT "$(RemoveText)"
!insertmacro MUI_UNPAGE_WELCOME
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_UNPAGE_FINISH

!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Spanish"
!insertmacro MUI_RESERVEFILE_LANGDLL

!macro Pair key es en
    LangString ${key} ${LANG_SPANISH} "${es}"
    LangString ${key} ${LANG_ENGLISH} "${en}"
!macroend
!insertmacro Pair WelcomeText "Instala o actualiza Deathrace ${VERSION} solo para tu usuario.$\r$\n$\r$\nCierra el juego antes de continuar. Tus ajustes y puntuaciones se conservarán." "Install or update Deathrace ${VERSION} for your account only.$\r$\n$\r$\nClose the game first. Your settings and scores will be kept."
!insertmacro Pair RemoveText "Se quitarán Deathrace y sus accesos directos. Tus ajustes y puntuaciones se conservarán." "Deathrace and its shortcuts will be removed. Your settings and scores will be kept."
!insertmacro Pair GameSection "Juego y acceso en Inicio" "Game and Start menu shortcut"
!insertmacro Pair DesktopSection "Acceso directo en el escritorio" "Desktop shortcut"
!insertmacro Pair Conflict "Ya existen archivos con el mismo nombre. No se sustituirán. Comprueba la carpeta y los accesos directos." "Files with the same name already exist and will not be replaced. Check the folder and shortcuts."
!insertmacro Pair WrongPath "La ruta no coincide con la instalación registrada para este usuario." "The path does not match the installation registered for this account."
!insertmacro Pair WriteFailed "No se pudo completar la operación. Cierra Deathrace y comprueba el espacio y los permisos de la carpeta." "Could not finish. Close Deathrace and check disk space and folder permissions."

Var Previous
Var HadDesktop
Var WantsDesktop

Function DirectoryPre
    ; Updates reuse the registered directory rather than orphaning old copies.
    ${If} $Previous != ""
        Abort
    ${EndIf}
FunctionEnd

Section "$(GameSection)" SecGame
    SectionIn RO
    ${If} $Previous == ""
        IfFileExists "$INSTDIR\deathrace.exe" conflict
        IfFileExists "$INSTDIR\deathrace.ico" conflict
        IfFileExists "$INSTDIR\Uninstall-Deathrace.exe" conflict
        IfFileExists "${LINK}" conflict
    ${ElseIf} $Previous != $INSTDIR
        MessageBox MB_ICONSTOP|MB_OK "$(WrongPath)" /SD IDOK
        Abort
    ${EndIf}
    Call ReadDesktopSelection
    ${If} $HadDesktop != 1
    ${AndIf} $WantsDesktop == 1
        IfFileExists "$DESKTOP\Deathrace.lnk" conflict
    ${EndIf}

    ClearErrors
    SetOutPath "$INSTDIR"
    IfErrors failed
    File /oname=deathrace.exe "${GAME_EXE}"
    File /oname=deathrace.ico "${ICON}"
    WriteUninstaller "$INSTDIR\Uninstall-Deathrace.exe"
    IfErrors failed
    WriteRegStr HKCU "${APP_KEY}" "Location" "$INSTDIR"
    WriteRegStr HKCU "${ARP_KEY}" "DisplayName" "Deathrace"
    WriteRegStr HKCU "${ARP_KEY}" "DisplayVersion" "${VERSION}"
    WriteRegStr HKCU "${ARP_KEY}" "DisplayIcon" "$INSTDIR\deathrace.ico"
    WriteRegStr HKCU "${ARP_KEY}" "InstallLocation" "$INSTDIR"
    WriteRegStr HKCU "${ARP_KEY}" "UninstallString" '"$INSTDIR\Uninstall-Deathrace.exe"'
    WriteRegDWORD HKCU "${ARP_KEY}" "NoModify" 1
    WriteRegDWORD HKCU "${ARP_KEY}" "NoRepair" 1
    CreateShortcut "${LINK}" "$INSTDIR\deathrace.exe" "" "$INSTDIR\deathrace.ico"
    IfErrors failed
    ${If} $HadDesktop == 1
    ${AndIf} $WantsDesktop == 0
        Delete "$DESKTOP\Deathrace.lnk"
        DeleteRegValue HKCU "${APP_KEY}" "Desktop"
    ${EndIf}
    Goto done
    conflict:
        MessageBox MB_ICONSTOP|MB_OK "$(Conflict)" /SD IDOK
        Abort
    failed:
        MessageBox MB_ICONSTOP|MB_OK "$(WriteFailed)" /SD IDOK
        Abort
    done:
SectionEnd

Section /o "$(DesktopSection)" SecDesktop
    ClearErrors
    CreateShortcut "$DESKTOP\Deathrace.lnk" "$INSTDIR\deathrace.exe" "" "$INSTDIR\deathrace.ico"
    IfErrors 0 +3
        MessageBox MB_ICONSTOP|MB_OK "$(WriteFailed)" /SD IDOK
        Abort
    WriteRegDWORD HKCU "${APP_KEY}" "Desktop" 1
SectionEnd

Function ReadDesktopSelection
    StrCpy $WantsDesktop 0
    ${If} ${SectionIsSelected} ${SecDesktop}
        StrCpy $WantsDesktop 1
    ${EndIf}
FunctionEnd

Function .onInit
    SetShellVarContext current
    !insertmacro MUI_LANGDLL_DISPLAY
    ReadRegStr $Previous HKCU "${APP_KEY}" "Location"
    ReadRegDWORD $HadDesktop HKCU "${APP_KEY}" "Desktop"
    ${If} $HadDesktop == 1
        !insertmacro SelectSection ${SecDesktop}
    ${EndIf}
FunctionEnd

Function un.onInit
    SetShellVarContext current
    !insertmacro MUI_UNGETLANGUAGE
    ReadRegStr $Previous HKCU "${APP_KEY}" "Location"
    ${If} $Previous != $INSTDIR
        MessageBox MB_ICONSTOP|MB_OK "$(WrongPath)" /SD IDOK
        Abort
    ${EndIf}
FunctionEnd

Section "Uninstall"
    ReadRegDWORD $HadDesktop HKCU "${APP_KEY}" "Desktop"
    ClearErrors
    Delete "$INSTDIR\deathrace.exe"
    IfErrors failed
    Delete "$INSTDIR\deathrace.ico"
    Delete "${LINK}"
    ${If} $HadDesktop == 1
        Delete "$DESKTOP\Deathrace.lnk"
    ${EndIf}
    Delete "$INSTDIR\Uninstall-Deathrace.exe"
    IfErrors failed
    DeleteRegKey HKCU "${ARP_KEY}"
    DeleteRegKey HKCU "${APP_KEY}"
    RMDir "$INSTDIR"
    Goto done
    failed:
        MessageBox MB_ICONSTOP|MB_OK "$(WriteFailed)" /SD IDOK
        Abort
    done:
SectionEnd
