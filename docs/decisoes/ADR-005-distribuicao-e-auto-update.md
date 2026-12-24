# ADR-005 — Distribuição, Auto-Update (`tauri-plugin-updater`) e Desinstalação Limpa

- **Status:** Aceito (revisado após auditoria técnica)
- **Data:** 2026-12-24

## Contexto
O **VoiceBox** será instalado e usado em pelo menos **dois computadores separados** (Lucas e sua namorada). Conforme calibrarmos os presets na Fase 4 e lançarmos a v1.1 (múltiplos perfis), atualizar o app manualmente via `.zip`/`.exe` quebraria a proposta de simplicidade. Além disso, desinstalar o app precisa limpar completamente a integração com o Equalizer APO sem quebrar o restante do `config.txt` nem apagar o setup durante um auto-update.

## Decisão
Adotar o pipeline oficial de empacotamento e atualização do **Tauri v2** já a partir da **Fase 4**:

1. **Instalador Windows nativo (`currentUser` NSIS):**
   - Gerar instalador **NSIS (`.exe`)** em modo `installMode: "currentUser"` (`%LOCALAPPDATA%`), criando atalho no Menu Iniciar e desinstalador sem exigir UAC a cada atualização.
   - **Nota sobre SmartScreen:** sem certificado pago EV/OV, o **primeiro download manual** do `.exe` exibirá o aviso único do Windows SmartScreen (*"Mais informações → Executar assim mesmo"*). Atualizações posteriores via `tauri-plugin-updater` são baixadas direto pelo Rust (sem *Mark of the Web*) e passam limpas.
2. **Auto-Update assinado (`tauri-plugin-updater`):**
   - Configurar `plugins.updater.windows.installMode: "passive"` para evitar erro UAC 740.
   - Cada release publica `latest.json` + instalador assinado com chave Ed25519 do Tauri em endpoint HTTPS **público** (GitHub Releases público — mesmo que o código-fonte fique privado — ou Cloudflare Pages/R2).
   - No hook `on_before_exit` do updater, encerrar a worker thread `cpal` e marcar `allow_exit = true` para que `RunEvent::ExitRequested` não bloqueie a substituição do `.exe` pelo NSIS.
   - Experiência no cliente: banner discreto **"Nova versão vX.Y disponível — Atualizar"** → 1 clique baixa (~8–15 MB), valida assinatura, atualiza preservando `%APPDATA%\VoiceBox\state.json` e o setup do Equalizer APO, e reabre pronto.
3. **Desinstalação limpa protegida (`NSIS_HOOK_PREUNINSTALL`):**
   - Incluir hook NSIS estritamente guardado por **`${If} $UpdateMode == 0`** (garantindo que nunca execute durante auto-updates `/UPDATE`):
     1. Sobrescrever `<EqualizerAPO>\config\voicebox\mic.txt` com um comentário vazio (funciona sem UAC pela ACL do usuário, desligando imediatamente o DSP).
     2. Chamar `voicebox.exe --uninstall-cleanup` elevado (`runas`) — interceptado antes do `tauri-plugin-single-instance` — para remover apenas a linha `Include: voicebox\mic.txt` do `config.txt`, apagar `config\voicebox\`, `voicebox_tmp\` e `VSTPlugins\voicebox\`, e limpar registro de autostart.

## Consequências
- **Positivas:** atualizações em 1 clique entre os dois PCs já durante a calibração da Fase 4, zero resíduo no Equalizer APO ao desinstalar e zero risco de auto-update apagar configurações.
- **Cuidados necessários:** guardar a chave privada Ed25519 fora do repositório (ex: GitHub Secrets) e manter compatibilidade retroativa do `schema_version` no `state.json`.
