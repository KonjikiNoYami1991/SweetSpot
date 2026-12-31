; What our Windows installer does besides Tauri's own work. The person chooses between "only me" and
; "all users"; whatever they choose, one copy is left.
Var OtherSetup ; uninstaller of the copy made the other way
Var OtherDir
Var OtherMode
Var OtherStart ; how that copy starts with the computer, if it does

!macro NSIS_HOOK_PREINSTALL
  ${If} $MultiUser.InstallMode == "AllUsers"
    ReadRegStr $OtherSetup HKCU "${UNINSTKEY}" "UninstallString"
    StrCpy $OtherMode "/CurrentUser"
  ${ElseIf} $MultiUser.Privileges == "Admin"
    ReadRegStr $OtherSetup HKLM "${UNINSTKEY}" "UninstallString"
    StrCpy $OtherMode "/AllUsers"
  ${EndIf}
  ${If} $OtherSetup != ""
    StrCpy $OtherSetup $OtherSetup -1 1 ; without the quotes
    ${GetParent} $OtherSetup $OtherDir
    !insertmacro CheckIfAppIsRunning "$OtherDir\${MAINBINARYNAME}.exe" "${PRODUCTNAME}"
    ReadRegStr $OtherStart HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "${PRODUCTNAME}"
    ; Settings stay: they are not the uninstaller's to remove unless it is asked to.
    ; `_?=` makes it work in place, so that we can wait for it. Then it cannot delete itself.
    ExecWait '"$OtherSetup" /S $OtherMode _?=$OtherDir'
    Delete "$OtherSetup"
    SetOutPath $INSTDIR
    RMDir "$OtherDir"
    ${If} $OtherStart != ""
      nsis_tauri_utils::StrReplace "$OtherStart" "$OtherDir\" "$INSTDIR\"
      Pop $OtherStart
      WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "${PRODUCTNAME}" "$OtherStart"
    ${EndIf}
  ${EndIf}
!macroend

; Closing the app from here does not let it give the programs their volume back: do it now.
!macro NSIS_HOOK_POSTINSTALL
  ExecWait '"$INSTDIR\${MAINBINARYNAME}.exe" --restore'
!macroend
!macro NSIS_HOOK_PREUNINSTALL
  !insertmacro CheckIfAppIsRunning "$INSTDIR\${MAINBINARYNAME}.exe" "${PRODUCTNAME}"
  ExecWait '"$INSTDIR\${MAINBINARYNAME}.exe" --restore'
!macroend
