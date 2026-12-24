# VoiceBox

> Aplicativo desktop minimalista em **Tauri v2 (Rust + Svelte/TypeScript/Tailwind)** para aplicar processamento de voz estilo **Logitech Blue VO!CE** diretamente no microfone real do **QCY Heroad GT2** via **Equalizer APO** — sem criar microfone virtual.

---

## Navegação da Documentação

### Visão & Planejamento
- [Visão Geral do Produto](docs/00-visao-geral.md) — objetivo, usuários (PCs separados), escopo da v1 (perfil único) e evolução para múltiplos perfis na v1.1.
- [Roadmap de Fases](docs/01-roadmap.md) — etapas de validação, MVP funcional e recursos planejados para v1.1+.

### Pesquisa Técnica e de Mercado *(branch `research`)*
Os estudos exploratórios iniciais ficam isolados na branch [`research`](https://github.com/LucasAmaral42/voicebox/tree/research/docs/pesquisa) para manter a `main` focada na fonte da verdade do projeto:
- [01 — Projetos Existentes e Lições de UX](https://github.com/LucasAmaral42/voicebox/blob/research/docs/pesquisa/01-projetos-existentes.md)
- [02 — Arquitetura do Equalizer APO e VST2](https://github.com/LucasAmaral42/voicebox/blob/research/docs/pesquisa/02-equalizer-apo-arquitetura.md)
- [03 — DSP Vocal e Stack GUI em Rust](https://github.com/LucasAmaral42/voicebox/blob/research/docs/pesquisa/03-dsp-vocal-e-stack-rust.md)

### Decisões de Arquitetura (ADRs)
- [ADR-001 — Motor de Áudio via Equalizer APO (Sem Microfone Virtual)](docs/decisoes/ADR-001-motor-audio-equalizer-apo.md)
- [ADR-002 — Stack de Interface: Tauri v2 + Rust + Svelte 5 + Tailwind CSS](docs/decisoes/ADR-002-stack-tauri-rust-svelte.md)
- [ADR-003 — Cadeia DSP Híbrida (Filtros Nativos APO + Plugins VST2 64-bit)](docs/decisoes/ADR-003-cadeia-dsp-hibrida.md)
- [ADR-004 — Estratégia de UX, Minimalismo e Faseamento de Perfis](docs/decisoes/ADR-004-estrategia-ux-perfis.md)
- [ADR-005 — Distribuição e Atualizações Automáticas (`tauri-plugin-updater`)](docs/decisoes/ADR-005-distribuicao-e-auto-update.md)

### Especificações
- [Sonda Real de Hardware — QCY Heroad GT2](docs/specs/sonda-hardware-gt2.md) — formato 48 kHz mono, 3 GUIDs históricos e APOs do fabricante (`THXAPO` / `VocaEffectPack`).
- [UX, Telas e Fluxos](docs/specs/ux-telas-e-fluxos.md) — layout estilo Linear/Apple, bandeja do Windows, teste de voz e 3 controles humanos.
- [Presets e Parâmetros DSP](docs/specs/presets-e-parametros-dsp.md) — calibração inicial dos 4 presets para voz masculina e feminina.
- [Setup Guiado e Integração com Equalizer APO](docs/specs/setup-guiado-e-integracao-apo.md) — instalação única, permissões de pasta, escrita atômica e verificações de integridade.

---

## Status Atual

- **Fase atual:** Definição e Documentação (`concluída`).
- **Código-fonte:** Ainda não iniciado intencionalmente — aguardando revisão das especificações e aprovação para começar a Fase 1.
