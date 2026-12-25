# VoiceBox

> Aplicativo desktop minimalista para Windows em **Tauri v2 (Rust + Svelte 5 + Tailwind CSS)** que aplica processamento vocal de estúdio em tempo real diretamente no seu microfone real via **Equalizer APO** — sem criar microfone virtual.

---

## Download e Instalação (Windows 10/11 64-bit)

1. Baixe o instalador mais recente em [**GitHub Releases**](https://github.com/LucasAmaral42/voicebox/releases/latest) (`VoiceBox_x.x.x_x64-setup.exe`).
2. Execute o instalador e abra o **VoiceBox**.
   - **Nota sobre Windows SmartScreen:** por ser um projeto open-source sem certificado pago de assinatura Authenticode, o Windows pode exibir a tela *"O Windows protegeu o computador"*. Clique em **Mais informações → Executar assim mesmo**. Todos os binários são compilados publicamente via GitHub Actions a partir deste repositório.
3. Na primeira abertura, clique em **`Instalar tudo automaticamente (Admin)`**:
   - Instala silenciosamente o **Equalizer APO 1.4.2 (64-bit)** (validado por SHA-256);
   - Baixa e instala os plugins VST2 oficiais (`ReaGate`, `ReaComp`, `RNNoise`, `LoudMax64`) com validação SHA-256;
   - Configura permissões seguras por SID e remove o `-6 dB` de fábrica do `config.txt`;
   - Abre o **Device Selector** automaticamente — basta marcar **apenas o seu microfone** em *Capture devices* e clicar em **OK**.
4. Volte ao VoiceBox, clique em **`Verificar novamente`** e escolha seu preset!

> **Atualizações automáticas:** versões futuras são detectadas e instaladas em 1 clique direto pelo app via `tauri-plugin-updater` (assinadas com Ed25519).

---

## Recursos

- **Sem microfone virtual:** processa o microfone físico real (compatível com Discord, jogos, OBS, Teams, etc., sem VB-Cable).
- **Presets prontos (Base Masculina e Feminina):**
  - **Emissor 1 (Studio Broadcast):** `HPF 61 Hz`, `RNNoise` + `ReaGate -35 dB`, EQ de 3 bandas (`160 Hz / 900 Hz / 4550 Hz`), De-Esser, Compressor e Limiter `LoudMax64` ISP.
  - **Limpo:** natural para o dia a dia.
  - **Broadcast:** voz encorpada estilo rádio/podcast.
  - **Clareza:** destaque vocal em jogos e calls.
  - **Noite:** falar baixo com ganho e redução de ruído forte.
- **Controles rápidos salvos por preset:** Redução de Ruído (`Off | Leve | Forte`), `Graves / Corpo` (`-3..+3`) e `Clareza` (`-3..+3`).
- **Teste de voz integrado (6s):** grava e reproduz em loop pós-efeito para comparar **Ativo vs. Desligado**.
- **Leve e silencioso:** inicia minimizado na bandeja do Windows (`--minimized`), desliga o medidor de microfone quando a janela fecha e coloca em **Bypass** ao sair pela bandeja.

---

## Arquitetura e Documentação

### Visão & Planejamento
- [Visão Geral do Produto](docs/00-visao-geral.md)
- [Roadmap de Fases](docs/01-roadmap.md)

### Decisões de Arquitetura (ADRs)
- [ADR-001 — Motor de Áudio via Equalizer APO (Sem Microfone Virtual)](docs/decisoes/ADR-001-motor-audio-equalizer-apo.md)
- [ADR-002 — Stack de Interface: Tauri v2 + Rust + Svelte 5 + Tailwind CSS](docs/decisoes/ADR-002-stack-tauri-rust-svelte.md)
- [ADR-003 — Cadeia DSP Híbrida (Filtros Nativos APO + Plugins VST2 64-bit)](docs/decisoes/ADR-003-cadeia-dsp-hibrida.md)
- [ADR-004 — Estratégia de UX, Minimalismo e Faseamento de Perfis](docs/decisoes/ADR-004-estrategia-ux-perfis.md)
- [ADR-005 — Distribuição e Atualizações Automáticas (`tauri-plugin-updater`)](docs/decisoes/ADR-005-distribuicao-e-auto-update.md)

### Especificações & Pesquisa
- [Sonda Real de Hardware — QCY Heroad GT2](docs/specs/sonda-hardware-gt2.md)
- [UX, Telas e Fluxos](docs/specs/ux-telas-e-fluxos.md)
- [Presets e Parâmetros DSP](docs/specs/presets-e-parametros-dsp.md)
- [Setup Guiado e Integração com Equalizer APO](docs/specs/setup-guiado-e-integracao-apo.md)
- [Pesquisa Técnica Inicial *(branch `research`)*](https://github.com/LucasAmaral42/voicebox/tree/research/docs/pesquisa)

---

## Desenvolvimento Local

```bash
npm install
npm run check                                           # svelte-check (0 erros)
npm run dev                                             # preview da UI no navegador (modo mock)
cargo test --workspace                                  # testes unitários do núcleo DSP/config
cargo clippy --workspace --all-targets -- -D warnings   # lint Rust
cargo build --release -p voicebox                       # binário release em target/release/voicebox.exe
```

### Publicando uma nova Release

1. Atualize a versão em `package.json`, `src-tauri/Cargo.toml` e `src-tauri/tauri.conf.json` via Pull Request.
2. Após o merge na `main`, crie a tag (ex.: `git tag v0.1.1`) e envie (`git push origin v0.1.1`).
3. O GitHub Actions (`.github/workflows/release.yml`) compila o instalador NSIS assinado e publica automaticamente na aba **Releases** com `latest.json` para auto-update.

---

## Licença e Aviso Legal

Distribuído sob a licença **MIT** — veja o arquivo [LICENSE](LICENSE).

Este é um projeto independente e **não possui qualquer afiliação, endosso ou vínculo** com Logitech, Blue Microphones, QCY, Equalizer APO, Cockos (ReaPlugs), Werman (RNNoise) ou Thomas Mundt (LoudMax). Todas as marcas registradas pertencem aos seus respectivos proprietários. Nenhum binário de terceiros é redistribuído neste repositório; os componentes oficiais são baixados diretamente das fontes originais no computador do usuário com verificação de integridade SHA-256.
