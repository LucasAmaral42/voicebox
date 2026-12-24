# Roadmap do Projeto — VoiceBox

```mermaid
flowchart LR
    F0["Fase 0: Docs & Auditoria"] --> F1["Fase 1: Sonda GT2, Ambiente & APO"]
    F1 --> F2["Fase 2: Áudio Live (cpal) & Presets"]
    F2 --> F3["Fase 3: UI Linear/Apple (Svelte 5)"]
    F3 --> F4["Fase 4: Instalador, Updater & 2 PCs"]
    F4 --> F5["Fase 5 (v1.1): Múltiplos Perfis"]
```

---

## Fase 0 — Pesquisa, Documentação e Auditoria *(Concluída)*
- [x] Mapeamento de ferramentas existentes e lacunas de UX.
- [x] Estudo técnico da integração programática com Equalizer APO e VST2.
- [x] Definição da cadeia DSP vocal (masculina vs. feminina) e stack Tauri v2 + Rust + Svelte 5.
- [x] Entrevista de requisitos, auditoria técnica em 3 frentes (Áudio/APO, Tauri/Windows, UX/Docs) e fechamento dos ADRs 001–005.

## Fase 1 — Sonda de Hardware (GT2), Ambiente e Motor APO
- [x] **Sonda inicial obrigatória no QCY Heroad GT2 real** ([ver resultados](specs/sonda-hardware-gt2.md)):
  - [x] Lido `MMDevices\Audio\Capture`: **`48000 Hz, 1 ch (mono), 16-bit`** confirmado (RNNoise suportado; 3 GUIDs históricos distintos confirmam uso de `VID/PID`).
  - [x] Inspecionado `Capture\FxProperties`: detectado **`THX Spatial Audio` (`THXAPO`)** e **`VocaEffectPack`** em 1 endpoint — validar convivência com "Use original APO" marcado vs. desmarcado na Fase 1B.
- [x] Instalar toolchain Rust (`rustup` + MSVC Build Tools), Node.js e validar build do workspace MSVC.
- [ ] Validar **Equalizer APO** no microfone real do QCY Heroad GT2 (`SFX/EFX`, convivência com `THXAPO` / `VocaEffectPack`).
- [ ] Mapear empiricamente as curvas e nomes exatos dos parâmetros dos plugins VST2 escolhidos (`ReaGate`, `ReaComp`, `RNNoise`, `Limiter`).
- [x] Criar projeto base **Tauri v2** (`"windows": []`, `tauri-plugin-single-instance`, interceptação de `--elevated-setup` / `--uninstall-cleanup` antes do `Builder`) + módulo Rust `apo`:
  - [x] Enumeração de endpoints de captura via Windows Core Audio (`{GUID}`, `friendly_name`, `VID/PID`, `GetMixFormat`, `GetMute`).
  - [x] Verificação completa de saúde do APO (`ConfigPath`, `FxProperties` CLSID, `Disable_SysFx`, `DeviceState == ACTIVE`, escrita em `mic.txt`).
  - [x] Gerador de `mic.txt` na ordem correta (`HPF -> RNNoise -> Gate -> EQ -> Preamp/Comp -> Limiter`, com clamp de Nyquist `< 0.45 * sr`, adaptação mono/estéreo e reset `Device: all` + `Stage: post-mix capture` + `Channel: all`).
  - [x] Escrita atômica via pasta irmã `EqualizerAPO\voicebox_tmp\` + retry `MoveFileExW` + hash-check + debounce (200 ms).
  - [x] Setup elevado pontual (`ShellExecuteExW` com `"runas"` + SIDs numéricos `*S-1-5-19` e SID do usuário, pastas, ACLs e `Include`).
  - [x] Download oficial automático com verificação SHA-256 dos plugins VST2 no Setup Guiado (`vst_catalog.rs` / `vst_installer.rs` / `setup.rs`).

## Fase 2 — Captura Pós-APO (`cpal`) e Calibração dos Presets
- [x] Implementar worker thread dedicada para `cpal` (isolando `cpal::Stream` `!Send`), ativa **somente com a janela aberta** (desligada imediatamente ao fechar para a bandeja):
  - [x] Medidor de nível em tempo real (Peak/RMS via `AtomicU32`) com reconexão automática após `AUDCLNT_E_DEVICE_INVALIDATED`.
  - [x] Gravador em memória (6 s) + reprodução em loop com upmix mono → estéreo/7.1 e resample caso a saída difira da entrada.
- [x] Implementar persistência atômica de estado em `%APPDATA%\VoiceBox\state.json` (com `preset_overrides` por preset, `VID/PID` do mic e array `profiles` preparado para v1.1).
- [ ] Calibrar na prática os 4 presets (`Limpo`, `Broadcast`, `Clareza`, `Noite`) para Base Masculina e Base Feminina no QCY Heroad GT2 (validando interação com ENC por hardware).

## Fase 3 — Interface Minimalista (Estilo Linear / Apple) e Bandeja
- [x] Construir tela principal PT-BR ultra limpa (**Tauri v2 + Svelte 5 + TypeScript + Tailwind CSS**, frontend stateless hidratado via `get_app_state`):
  - [x] Cabeçalho com seletor discreto de microfone (`QCY Heroad GT2 · 48 kHz ▾`), menu `⋯` (Autostart, Refazer setup, Copiar diagnóstico, Verificar atualizações) e botão Ligar/Desligar.
  - [x] Barra VU ao vivo + estados claros (fone desligado, mic mutado, ≠ 48 kHz, APO desconectado).
  - [x] Seletor discreto de **Base Vocal** (`Masculina` | `Feminina`).
  - [x] 4 cards de presets + 3 controles humanos salvos por preset (`Redução de Ruído`, `Graves / Corpo`, `Clareza`) + `Restaurar`.
  - [x] Botão de teste `Gravar e Ouvir (6s)` com aviso *"Regrave para ouvir a alteração"* caso controles mudem durante o loop.
  - [x] Fluxo de Setup Guiado (com abertura automática na 1ª execução se faltar APO/Include/permissão) + card final de configuração recomendada no Discord/Windows (desligar Krisp/AGC/Modo Exclusivo).
- [x] Configurar System Tray nativo (`show_menu_on_left_click(false)`):
  - [x] Clique esquerdo abre/recria a janela; clique direito exibe Presets, Ligar/Desligar, Abrir e `Sair` (que escreve Bypass e libera `allow_exit`).
  - [x] `RunEvent::ExitRequested` controlado por `allow_exit` + destruição da WebView ao fechar (com `wry >= 0.57.4` e `.disable_drag_drop_handler()`).
- [x] Configurar `tauri-plugin-autostart` com `["--minimized"]`.

## Fase 4 — Empacotamento NSIS, Auto-Updater e Testes Reais (Nos 2 PCs)
- [x] Configurar instalador Windows **NSIS (`currentUser`)** + hook `NSIS_HOOK_PREUNINSTALL` protegido por `${If} $UpdateMode == 0` para desinstalação limpa do Equalizer APO.
- [ ] Configurar **`tauri-plugin-updater`** (`installMode: "passive"`, assinatura Ed25519 + `latest.json` no GitHub Releases).
- [ ] Instalar no seu PC e no PC da sua namorada e validar em chamadas reais (Discord, jogos, Meet), afinando presets via atualizações em 1 clique.

## Fase 5 (v1.1) — Múltiplos Perfis e Polimento *(Somente após Fase 4 aprovada)*
- [ ] Suporte a criar, renomear, editar cor/base vocal, excluir e alternar rapidamente entre múltiplos perfis na tela e pela bandeja do Windows.
- [ ] Monitoramento contínuo em segundo plano para detectar silenciosamente resets do Windows Update.
- [ ] Atalhos globais de teclado (opcional).
