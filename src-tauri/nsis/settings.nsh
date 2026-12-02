; Stage a complete file in its destination directory. MoveFileW never replaces
; another writer's file. The source and destination may be on different drives.
Var SettingsSource
Var SettingsTarget
Var SettingsStage

Function SeedMissingFile
  ${If} ${FileExists} "$SettingsTarget"
    Return
  ${EndIf}
  ${GetParent} "$SettingsTarget" $0
  ClearErrors
  GetTempFileName $SettingsStage "$0"
  IfErrors seedFailed
  System::Call 'kernel32::CopyFileW(w "$SettingsSource", w "$SettingsStage", i 0) i.r0'
  ${If} $0 <> 0
    System::Call 'kernel32::MoveFileW(w "$SettingsStage", w "$SettingsTarget") i.r0'
    ${If} $0 <> 0
      Return
    ${EndIf}
  ${EndIf}
  Delete "$SettingsStage"
  IfFileExists "$SettingsTarget" seedDone
  seedFailed:
    SetErrorLevel 5
    Quit
  seedDone:
FunctionEnd

; Hooks are included before Tauri declares the WebView2 and Install sections.
; Dispatch here so repairing the config cannot stop the running app, change
; the registered installation or run any prerequisite installers.
Section -WiseNoteConfigRepair
  ClearErrors
  ${GetOptions} $CMDLINE "/WISECONFIG=" $1
  ${IfNot} ${Errors}
    ${GetFileVersion} "$EXEPATH" $2
    ${If} $2 != "$1.0"
      SetErrorLevel 13
      Quit
    ${EndIf}
    StrCpy $SettingsTarget "$EXEDIR\settings.toml"
    ${IfNot} ${FileExists} "$SettingsTarget"
      StrCpy $SettingsSource "$EXEDIR\settings.recovery.toml"
      ${IfNot} ${FileExists} "$SettingsSource"
        InitPluginsDir
        StrCpy $SettingsSource "$PLUGINSDIR\settings.toml"
        nsExec::ExecToStack '"$SYSDIR\curl.exe" --fail --silent --location --proto "=https" --proto-redir "=https" --max-time 20 --output "$SettingsSource" "https://raw.githubusercontent.com/nilesthump/WiseNote/v$1/src-tauri/nsis/settings.toml"'
        Pop $0
        Pop $2
        ${If} $0 != "0"
          SetErrorLevel 12029
          Quit
        ${EndIf}
        ; Reject captive portal / proxy responses and templates from a different
        ; revision. The versioned download must match this installer bytewise.
        File "/oname=$PLUGINSDIR\expected.toml" "${TAURIDIR}\nsis\settings.toml"
        nsExec::ExecToStack '"$SYSDIR\fc.exe" /b "$SettingsSource" "$PLUGINSDIR\expected.toml"'
        Pop $0
        Pop $2
        ${If} $0 != "0"
          SetErrorLevel 12029
          Quit
        ${EndIf}
      ${EndIf}
      Call SeedMissingFile
    ${EndIf}
    SetErrorLevel 0
    Quit
  ${EndIf}
SectionEnd

!macro NSIS_HOOK_POSTINSTALL
  StrCpy $SettingsTarget "$INSTDIR\settings.toml"
  ${IfNot} ${FileExists} "$SettingsTarget"
    StrCpy $SettingsSource "$INSTDIR\settings.recovery.toml"
    ${IfNot} ${FileExists} "$SettingsSource"
      StrCpy $SettingsSource "$APPDATA\${BUNDLEID}\settings.toml"
      ${IfNot} ${FileExists} "$SettingsSource"
        InitPluginsDir
        File "/oname=$PLUGINSDIR\settings.toml" "${TAURIDIR}\nsis\settings.toml"
        StrCpy $SettingsSource "$PLUGINSDIR\settings.toml"
      ${EndIf}
    ${EndIf}
    Call SeedMissingFile
  ${EndIf}
  StrCpy $SettingsSource "$SettingsTarget"
  StrCpy $SettingsTarget "$INSTDIR\settings.recovery.toml"
  Call SeedMissingFile

  ; Retain this exact version's installer even if the original download moves.
  ClearErrors
  GetTempFileName $SettingsStage "$INSTDIR"
  IfErrors cacheFailed
  System::Call 'kernel32::CopyFileW(w "$EXEPATH", w "$SettingsStage", i 0) i.r0'
  ${If} $0 <> 0
    System::Call 'kernel32::MoveFileExW(w "$SettingsStage", w "$INSTDIR\WiseNote-repair.exe", i 9) i.r0'
    ${If} $0 <> 0
      Goto cacheDone
    ${EndIf}
  ${EndIf}
  Delete "$SettingsStage"
  cacheFailed:
    SetErrorLevel 5
    Abort "Cannot retain the WiseNote configuration installer."
  cacheDone:
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  Delete "$INSTDIR\WiseNote-repair.exe"
  ${If} $DeleteAppDataCheckboxState = 1
  ${AndIf} $UpdateMode <> 1
    Delete "$INSTDIR\settings.toml"
    Delete "$INSTDIR\settings.recovery.toml"
    Delete "$INSTDIR\settings.lock"
  ${EndIf}
  RMDir "$INSTDIR"
!macroend
