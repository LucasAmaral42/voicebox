# Visão Geral do Produto

> **Nome do projeto:** `VoiceBox`  
> **Hardware alvo inicial:** Headset **QCY Heroad GT2** (uso recomendado via dongle 2.4 GHz ou cabo USB-C; taxa de amostragem e canais validados na sonda inicial da Fase 1)  
> **Sistema Operacional:** Windows 10 / 11 (64-bit)  
> **Idioma da Interface:** Português (PT-BR)

---

## 1. Problema

O aplicativo oficial **HEROAD Audio+** do QCY Heroad GT2 oferece apenas ajustes de saída (THX Spatial Audio, equalizador dos fones, reforço de graves/agudos e clareza vocal na reprodução), sem controles de processamento para o **microfone**.

Ao mesmo tempo:
- Ferramentas prontas completas como **SteelSeries Sonar** ou **Peace Equalizer** são visualmente poluídas e difíceis para uso casual no dia a dia.
- Soluções que criam **microfones virtuais** (VB-Cable) exigem reconfigurar Discord, jogos e navegador, além de adicionar complexidade desnecessária.

## 2. Objetivo

Criar um aplicativo desktop em **Tauri v2 (Rust + Svelte 5 + TypeScript + Tailwind CSS)** que entrega uma experiência parecida com o **Logitech Blue VO!CE** diretamente sobre o **microfone real** do headset (via **Equalizer APO**), com interface **escura, ultra minimalista (estilo Linear / Apple)** e simples o bastante para qualquer pessoa usar no próprio PC sem fricção.

## 3. Contexto de Uso (PCs Separados)

Você e sua namorada usarão o aplicativo em **computadores separados** (cada um no seu próprio PC).  
Por isso:
- **Na v1:** o app trabalha com **1 único perfil local por PC**, com um seletor simples de **Base Vocal (`Voz Masculina` | `Voz Feminina`)** para calibrar as frequências corretamente em cada máquina, além de um seletor discreto de microfone (caso haja webcam ou troca entre dongle 2.4 GHz e cabo USB-C).
- **Na v1.1 (após tudo funcionar e ser validado):** adicionamos suporte a **múltiplos perfis** (criar, renomear, editar e trocar rapidamente na tela ou pela bandeja).

## 4. Escopo da v1 (MVP Funcional)

### Entra na v1
- **Processamento no microfone real** via Equalizer APO (`Include:` isolado no final do `config.txt` por `Device: {GUID}` + `Stage: capture`, resetando `Device`, `Stage` e `Channel` ao final), sem interferir nos fones/THX.
- **Seletor discreto de microfone** no cabeçalho (com detecção de troca de porta USB via `VID/PID` e verificação de integridade do APO + `Disable_SysFx` ao abrir a janela).
- **Perfil único local** com escolha simples de **Base Vocal (`Masculina` | `Feminina`)**.
- **Botão principal Ligar / Desligar** (Bypass real do processamento).
- **4 presets prontos de 1 clique**, calibrados conforme a base vocal escolhida:
  - `Limpo` (natural)
  - `Broadcast` (estilo rádio/podcast)
  - `Clareza` (jogos/chamadas)
  - `Noite` (voz baixa sem sumir)
- **3 controles humanos simples** (salvos **por preset**, com botão `Restaurar`):
  - `Redução de Ruído` (`Off` / `Leve` / `Forte` — com proteção automática caso o microfone não opere em 48 kHz)
  - `Graves / Corpo` (`-3` a `+3`)
  - `Clareza` (`-3` a `+3`)
- **Teste de voz "Gravar e Ouvir"** (6 s capturados pós-APO via `cpal` WASAPI Shared Mode + reprodução em loop com upmix/resample para fones estéreo/7.1) + **medidor de volume (VU meter) ao vivo** (encerrado automaticamente quando a janela vai para a bandeja).
- **Bandeja do Windows (System Tray):** clique esquerdo abre/recria a janela; clique direito abre menu rápido (Ligar/Desligar, Presets, Abrir, `Sair` — que desliga o processamento/Bypass antes de encerrar).
- **Iniciar com o Windows** silenciosamente na bandeja (`"windows": []` + `--minimized`, zero processo WebView2 no boot).
- **Setup guiado dentro do app:** detecta Equalizer APO, configura pastas com 1 elevação UAC (`ShellExecuteExW` + SIDs numéricos), baixa plugins VST2 de fontes oficiais com checagem SHA-256 e exibe dica rápida de configuração recomendada no Discord/Windows.
- **Instalador Windows NSIS + Auto-Update (`tauri-plugin-updater`):** atualização assinada em 1 clique entre os dois PCs e desinstalação limpa (removendo o `Include:` do Equalizer APO apenas em desinstalação real, preservando durante auto-updates).

### Fica para v1.1+ (Pós-Validação do Áudio)
- **Múltiplos perfis** (criar, renomear, editar cor/base vocal, excluir e alternar rapidamente pela tela ou bandeja).
- Monitoramento contínuo em segundo plano de saúde do APO após Windows Updates (na v1 a checagem já roda toda vez que a janela é aberta).
- Atalhos globais de teclado (ex: mutar ou alternar preset/perfil in-game).
- Modo avançado opcional com curva paramétrica completa (se algum dia desejado).
