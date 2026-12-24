# Especificação — UX, Telas e Fluxos

## 1. Direção Visual (Linear / Apple Dark)

- **Paleta base:**
  - Fundo principal: `#0B0C0E`
  - Superfícies/cards: `#14161A` com borda `1px solid rgba(255, 255, 255, 0.08)`
  - Texto primário: `#F5F5F7` | Texto secundário: `#8E929B`
  - Cor de destaque (sutil): `#3B82F6`
  - Indicadores de status: Verde `#22C55E` (ativo/saudável), Âmbar `#F59E0B` (atenção / ≠ 48 kHz / nova porta USB), Vermelho `#EF4444` (clip / erro APO)
- **Janela:** compacta (~`400 × 600 px`), sem rolagem desnecessária, bordas limpas e frontend 100% stateless hidratado via `get_app_state` ao abrir.

---

## 2. Tela Principal da v1 (Perfil Único — Wireframe Conceitual)

```text
+----------------------------------------------------+
|  ● VoiceBox          [ ⋯ ]  [ Ativo / Desligado ◯ ]|
|  QCY Heroad GT2 · 48 kHz ▾                         |
+----------------------------------------------------+
|  [Banner opcional: Atualização / APO / ≠ 48 kHz]   |
+----------------------------------------------------+
|  NÍVEL DO MICROFONE (PÓS-EFEITO)                   |
|  [████████████████████░░░░░░░░░░░░]  -14 dB        |
|                                                    |
|  BASE VOCAL                  [ Masculina | Feminina]|
|                                                    |
|  PRESET                                            |
|  +----------------------+  +--------------------+  |
|  |  Limpo               |  |  Broadcast ★       |  |
|  |  Natural p/ dia a dia|  |  Encorpado / Rádio |  |
|  +----------------------+  +--------------------+  |
|  +----------------------+  +--------------------+  |
|  |  Clareza             |  |  Noite             |  |
|  |  Destaque em jogos   |  |  Falar baixo       |  |
|  +----------------------+  +--------------------+  |
|                                                    |
|  AJUSTE RÁPIDO (SALVO NO PRESET)         Restaurar |
|  Redução de Ruído   [ Off | Leve | Forte ]         |
|  Graves / Corpo     ───────●────────  (+1)         |
|  Clareza            ──────────●─────  (+2)         |
|                                                    |
|  +----------------------------------------------+  |
|  |  🎙  Testar minha voz (gravar 6s e ouvir)    |  |
|  +----------------------------------------------+  |
+----------------------------------------------------+
```

### Elementos de Navegação Discretos
- **Seletor de Microfone (`QCY Heroad GT2 · 48 kHz ▾`):** dropdown compacto listando endpoints ativos de captura com badge `✓ APO` ou `Configurar` (resolve troca entre dongle 2.4 GHz, cabo USB-C e webcams).
- **Menu `⋯` (overflow no topo):**
  - `✓ Iniciar com o Windows` (toggle `tauri-plugin-autostart`)
  - `Refazer setup do microfone`
  - `Copiar diagnóstico` (copia resumo de APO, sample rate, canais e último log para suporte rápido no 2º PC)
  - `Verificar atualizações` / Versão atual

---

## 3. Estados de Runtime (Obrigatórios na UI)

| Estado Detectado | Comportamento Visual na Tela |
| :--- | :--- |
| **Headset desligado / desconectado** | VU meter desativado com rótulo `"Microfone desconectado — aguardando reconexão..."` (reconecta automaticamente ao ligar o fone). |
| **Microfone mutado no Windows** | VU meter plano com badge `"Microfone mutado"` (via `IAudioEndpointVolume::GetMute`). |
| **Taxa de amostragem ≠ 48 kHz** | Banner âmbar explicando o limite de hardware; opção `Forte` (RNNoise) bloqueada com tooltip explicativo + atalho para abrir Propriedades de Gravação (`mmsys.cpl ,1`). |
| **APO desvinculado / `Disable_SysFx` ativo / ACL perdida** | Banner âmbar/vermelho no topo com botão **`Reparar`** (abre `DeviceSelector.exe` ou executa reparo elevado conforme a causa). |
| **Nova porta USB detectada (mesmo `VID/PID`, novo `{GUID}`)** | Migra automaticamente se APO já estiver ativo; caso contrário, banner âmbar *"Microfone em nova porta USB — re-vincular no Equalizer APO"*. |

---

## 4. Fluxos Principais do Dia a Dia

### Fluxo A — Bandeja do Windows (System Tray)
- **Clique esquerdo** (`show_menu_on_left_click(false)`): abre ou foca a janela principal (recriando a WebView se estava destruída e reiniciando o medidor `cpal`).
- **Clique direito:** abre o menu nativo:
  - `✓ Processamento Ativo` (toggle de Bypass)
  - `──────────────`
  - `  Limpo`
  - `✓ Broadcast`
  - `  Clareza`
  - `  Noite`
  - `──────────────`
  - `Abrir VoiceBox`
  - `Sair (desliga efeito)`
- **Fechar janela (`X`):** destrói a WebView e encerra a captura `cpal` (zero ícone laranja de mic no Windows 11, ~8–15 MB RAM), **mantendo o efeito ativo** no Equalizer APO.
- **Clicar em `Sair` na bandeja:** escreve Bypass no `mic.txt` (desligando o efeito), para o `cpal`, marca `allow_exit = true` e encerra o processo.

### Fluxo B — Testar a voz ("Gravar e Ouvir")
1. Usuário clica em **Testar minha voz (gravar 6s e ouvir)**.
2. Captura até **6 segundos** pós-APO via `cpal` (WASAPI Shared Mode) para buffer em RAM (pode clicar em **Parar** antes dos 6s).
3. Reproduz automaticamente em loop no fone padrão (com upmix mono → estéreo/7.1 e resample se necessário).
4. Controles durante a reprodução: `Parar teste` e `Regravar`.
5. **Aviso honesto:** se o usuário trocar preset ou mexer nos sliders durante o loop, exibe uma pílula discreta *"Regrave para ouvir a alteração"*. Para comparar com a voz original, basta desligar o botão principal e regravar.

### Fluxo C — Ajustar os 3 controles humanos (Salvos por Preset)
- Cada um dos 4 presets guarda separadamente seus ajustes (`preset_overrides` no `state.json`). Ao trocar de `Broadcast` para `Clareza` e voltar para `Broadcast`, o ajuste fino feito no `Broadcast` é preservado.
- O botão `Restaurar` redefine apenas o preset atual para o padrão de fábrica.
- Debounce de **200 ms** antes de gravar no `mic.txt` para evitar recriação repetida de VSTs durante o arraste.

### Fluxo D — Setup Guiado (primeira abertura ou reparo)
Checklist limpo em 5 passos:
1. **Base Vocal:** escolher `Voz Masculina` ou `Voz Feminina` (evita iniciar no padrão errado no PC da namorada).
2. **Equalizer APO:** Detectado ✓ / Baixar e instalar (avisa que reiniciar o serviço de áudio derruba calls ativas).
3. **Microfone vinculado:** selecionar o microfone na lista e confirmar vínculo no `DeviceSelector.exe` (SFX/EFX) + botão *"Verificar novamente"*.
4. **Permissão e Plugins VST2:** botão único **"Configurar automaticamente (Admin)"** que cria as pastas (`config\voicebox\`, `voicebox_tmp\`, `VSTPlugins\voicebox\`), aplica ACL por SID numérico, baixa os VST2 oficiais com verificação SHA-256 e adiciona `Include: voicebox\mic.txt` no fim do `config.txt`.
5. **Conferência Final & Dica Discord/Windows:** valida taxa de amostragem (48 kHz), Audio Enhancements ON, Modo Exclusivo OFF e exibe um card rápido recomendando desligar **Krisp / Supressão de Ruído** e **AGC** no Discord (e ajustar volume de entrada do Windows para ~85–90%) para evitar dupla filtragem.
