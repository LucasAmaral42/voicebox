; Hook NSIS do VoiceBox — limpeza segura do Equalizer APO na desinstalação real.
; Guardado estritamente por $UpdateMode == 0 para JAMAIS apagar a configuração
; durante auto-updates silenciosos (/UPDATE).

!macro NSIS_HOOK_PREUNINSTALL
  ${If} $UpdateMode == 0
    ReadRegStr $0 HKLM "SOFTWARE\EqualizerAPO" "ConfigPath"
    ${If} $0 != ""
      ; 1) Desativa o processamento imediatamente (não exige UAC pela ACL do usuário).
      ClearErrors
      FileOpen $1 "$0\voicebox\mic.txt" w
      ${IfNot} ${Errors}
        FileWrite $1 "# VoiceBox — desinstalado (Bypass)$\r$\n"
        FileClose $1
      ${EndIf}
    ${EndIf}

    ; 2) Remove Include: voicebox\mic.txt de config.txt e limpa diretórios com elevação UAC.
    ExecShell "runas" "$INSTDIR\voicebox.exe" "--uninstall-cleanup"
  ${EndIf}
!macroend
