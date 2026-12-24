# Especificação — Setup Guiado e Integração com Equalizer APO

## 1. Estrutura de Arquivos no Sistema (Caminhos Resolvidos Dinamicamente via Registro)

Os diretórios raiz são lidos dinamicamente de `HKLM\SOFTWARE\EqualizerAPO\InstallPath` e `ConfigPath` (nunca hardcoded):

```text
<InstallPath>\                         # Padrão: C:\Program Files\EqualizerAPO\
├── config\
│   ├── config.txt                     # Mantido intacto; recebe "Include: voicebox\mic.txt" NO FINAL
│   └── voicebox\                      # ACL por SID: *<user-sid>:(OI)(CI)M | *S-1-5-19:(OI)(CI)RX
│       └── mic.txt                    # Substituído atomicamente via MoveFileExW
├── voicebox_tmp\                      # Pasta irmã FORA de config\ (evita duplo reload do watcher!)
│   └── mic.txt.tmp                    # Mesma partição NTFS + mesma ACL (LOCAL SERVICE: Read)
└── VSTPlugins\
    └── voicebox\                      # ACL: *S-1-5-19:(OI)(CI)RX (LOCAL SERVICE Read)
        ├── rnnoise_mono.dll           # Baixado da release oficial werman/noise-suppression-for-voice (SHA-256)
        ├── rnnoise_stereo.dll         # Usado se nChannels == 2
        ├── reagate-standalone.dll     # Baixado/extraído do pacote oficial ReaPlugs (reaper.fm, SHA-256)
        ├── reacomp-standalone.dll     # Baixado/extraído do pacote oficial ReaPlugs (reaper.fm, SHA-256)
        └── LoudMax64.dll              # Baixado do oficial (ou alternativa MIT Airwindows, SHA-256)

%APPDATA%\VoiceBox\
└── state.json                         # Gravado atomicamente (state.json.tmp -> rename) + backup .bak se corrompido
```

---

## 2. Fluxo de Setup Único (Elevação UAC Pontual via `ShellExecuteExW`)

Para nunca mais pedir permissão de Administrador no uso diário — e funcionar inclusive em Windows PT-BR e contas padrão:

1. **Detecção do Equalizer APO:**
   - Ler `HKLM\SOFTWARE\EqualizerAPO\ConfigPath` e `InstallPath`.
   - Se não existir, exibir botão para baixar/instalar o Equalizer APO 64-bit (avisando que reiniciar o serviço de áudio derruba calls ativas).
2. **Enumeração de Microfones e Checagem Completa de Saúde do APO:**
   - Enumerar endpoints de captura ativos via Windows Core Audio (`IMMDeviceEnumerator`) coletando `{GUID}` (sem `{0.0.1.00000000}.`), `friendly_name`, `DEVPKEY_Device_HardwareIds` (`VID/PID`), `GetMixFormat()` (`sample_rate`, `channels`) e `GetMute()`.
   - Verificar **todas** as condições no endpoint escolhido:
     - `DeviceState == DEVICE_STATE_ACTIVE` (`1`)
     - CLSID `{EC1CC9CE-FAED-4822-828A-82A81A6F018F}` presente em `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\MMDevices\Audio\Capture\{GUID}\FxProperties`
     - `Disable_SysFx` (`{1da5d803-d492-4edd-8c23-e0c0ffee7f0e},5`) ausente ou `== 0` (evita falso positivo no Windows 11 24H2)
   - Se desvinculado, abrir `DeviceSelector.exe` (fallback `Configurator.exe`) elevado com instruções visuais para marcar o microfone em *Capture devices* (**SFX/EFX**) + botão *"Verificar novamente"*.
3. **Provisionamento com 1 clique Admin (`--elevated-setup`):**
   - Antes de elevar, o app obtém o **SID numérico exato do usuário atual** via `GetTokenInformation(TokenUser)`.
   - Invoca `voicebox.exe --elevated-setup --user-sid S-1-5-21-...` usando **`ShellExecuteExW`** (`SEE_MASK_NOCLOSEPROCESS`, `lpVerb = "runas"`) dentro de `spawn_blocking`, aguardando término (`WaitForSingleObject` + `GetExitCodeProcess`) e tratando cancelamento UAC (`ERROR_CANCELLED = 1223`).
   - O subcomando `--elevated-setup` é interceptado **no topo de `main()`, antes do `tauri-plugin-single-instance`**:
     - Cria `<ConfigPath>\voicebox\`, `<InstallPath>\voicebox_tmp\` e `<InstallPath>\VSTPlugins\voicebox\`.
     - Aplica ACL usando **SIDs numéricos** (`*S-1-5-19` para `LOCAL SERVICE` e `*<user-sid>` para o usuário — imune a idioma PT-BR/EN-US e contas padrão).
     - Instala os plugins VST2 64-bit já baixados e validados por **SHA-256** em `VSTPlugins\voicebox\`.
     - Anexa `Include: voicebox\mic.txt` **ao final** do `config.txt` somente se ainda não existir.
4. **Checagem de Taxa de Amostragem, Canais e Dica Discord:**
   - Exibe `sample_rate` e `channels` reais; se `!= 48000 Hz`, informa o limite de hardware para RNNoise e oferece atalho para `mmsys.cpl ,1`.
   - Exibe checklist rápido: *Audio Enhancements ON*, *Modo Exclusivo OFF*, *Voice Clarity do Windows OFF* e *Discord: desligar Krisp / Supressão de Ruído e AGC*.

---

## 3. Formato Gerado do `mic.txt` (Ordem Corrigida + Reset Completo)

```text
# Gerado automaticamente pelo VoiceBox — não editar manualmente
# Base Vocal: Masculina | Preset: Broadcast | 48000 Hz | 1 ch
Device: {abcca318-826a-4902-93ca-09cb416531e3}
Stage: capture

# 1. High-Pass nativo (0 ms — limpa graves antes de VAD e Gate)
Filter: ON HP Fc 80 Hz

# 2. RNNoise (emitido SOMENTE se sample_rate == 48000 e Redução de Ruído == Forte)
# VSTPlugin: Library "C:\Program Files\EqualizerAPO\VSTPlugins\voicebox\rnnoise_mono.dll" ChunkData "<base64>"

# 3. Noise Gate (opera sobre sinal não amplificado)
VSTPlugin: Library "C:\Program Files\EqualizerAPO\VSTPlugins\voicebox\reagate-standalone.dll" ...

# 4. EQ Paramétrico nativo (0 ms — bandas >= 0.45 * sample_rate omitidas automaticamente)
Filter: ON PK Fc 140 Hz Gain 3.0 dB Q 1.0
Filter: ON PK Fc 320 Hz Gain -3.5 dB Q 1.8
Filter: ON PK Fc 1000 Hz Gain -2.0 dB Q 2.0
Filter: ON PK Fc 3200 Hz Gain 2.0 dB Q 1.4
Filter: ON PK Fc 5500 Hz Gain -1.5 dB Q 3.0
Filter: ON HS Fc 9500 Hz Gain 2.0 dB Q 0.71

# 5. Preamp pós-Gate/EQ + Compressor
Preamp: 1.5 dB
VSTPlugin: Library "C:\Program Files\EqualizerAPO\VSTPlugins\voicebox\reacomp-standalone.dll" ...

# 6. Brickwall Limiter (ChunkData fixado para LoudMax64 ou parâmetros MIT)
VSTPlugin: Library "C:\Program Files\EqualizerAPO\VSTPlugins\voicebox\LoudMax64.dll" ChunkData "<base64>"

# Restaura escopo COMPLETO para jamais afetar fones / THX / regras subsequentes
Device: all
Stage: post-mix capture
Channel: all
```

---

## 4. Regras de Escrita Segura (Runtime em Rust)

1. **Comparação por hash:** se o texto gerado for idêntico ao último escrito, não tocar no disco (evita reinicialização desnecessária dos VSTs).
2. **Debounce:** alterações em sliders aguardam `200 ms` de estabilidade antes de gravar. Trocas de preset, base vocal ou Bypass gravam imediatamente.
3. **Escrita atômica em pasta irmã (sem duplo reload e sem perda de ACL NTFS):**
   - Gravar em `<InstallPath>\voicebox_tmp\mic.txt.tmp` (fora de `config\`, mesma partição NTFS, herdando `LOCAL SERVICE: Read`).
   - Chamar `sync_all()` e fechar o handle.
   - Mover atomicamente para `<ConfigPath>\voicebox\mic.txt` via `MoveFileExW(..., MOVEFILE_REPLACE_EXISTING)` dentro de um loop de retry (`5 tentativas × 25 ms`) para absorver `ERROR_SHARING_VIOLATION` / `ERROR_ACCESS_DENIED` transitórios enquanto `audiodg.exe` lê o arquivo.
4. **Falha degradada:** se falhar após os retries (ex: Equalizer APO reinstalado sem ACL), exibir banner de reparo rápido no topo da janela.

---

## 5. Modelo de Persistência (`%APPDATA%\VoiceBox\state.json`)

Gravado atomicamente (`state.json.tmp` → `sync_all()` → rename). Se o JSON estiver corrompido ao abrir, faz backup em `state.json.bak` e restaura defaults.

```json
{
  "schema_version": 1,
  "enabled": true,
  "device": {
    "guid": "{abcca318-826a-4902-93ca-09cb416531e3}",
    "friendly_name": "QCY Heroad GT2",
    "hardware_id": "USB\\VID_XXXX&PID_YYYY"
  },
  "active_profile_id": "default",
  "profiles": [
    {
      "id": "default",
      "name": "Padrão",
      "voice_base": "male",
      "preset": "broadcast",
      "preset_overrides": {
        "clean":     { "noise_reduction": null, "warmth": 0, "clarity": 0 },
        "broadcast": { "noise_reduction": null, "warmth": 0, "clarity": 0 },
        "clarity":   { "noise_reduction": null, "warmth": 0, "clarity": 0 },
        "night":     { "noise_reduction": null, "warmth": 0, "clarity": 0 }
      }
    }
  ]
}
```
*(Em `preset_overrides`, `"noise_reduction": null` significa "usar o padrão do preset".)*
