# ADR-003 — Cadeia DSP Híbrida (Filtros Nativos APO + VST2 64-bit)

- **Status:** Aceito (revisado após auditoria técnica)
- **Data:** 2026-12-24

## Contexto
Para replicar a qualidade vocal do **Logitech Blue VO!CE** dentro do Equalizer APO, precisamos de: filtro passa-alta, supressão de ruído por IA (opcional), noise gate, equalização paramétrica, pré-amp/compressor e limiter — tudo controlável programaticamente em Rust, respeitando licenças de software e limitações reais do hardware (taxa de amostragem e número de canais do QCY Heroad GT2).

## Decisão
Utilizar uma **cadeia híbrida na ordem correta de engenharia de áudio** (nunca amplificando antes de RNNoise/Gate):

```text
[Mic Real (sr, ch)]
  -> 1. High-Pass Filter (Filter: ON HP — nativo APO, 0 ms; remove graves antes de VAD/Gate)
  -> 2. RNNoise (opcional, SOMENTE se sr == 48000 Hz e Redução de Ruído == Forte;
                 seleciona DLL mono ou stereo conforme nChannels)
  -> 3. Noise Gate (reagate-standalone.dll — pares chave-valor calibrados)
  -> 4. Equalizador Paramétrico (Filter: ON PK / HS com Q explícito — nativo APO, 0 ms;
                 omite/limita bandas com Fc >= 0.45 * sr para evitar erro de Nyquist)
  -> 5. Preamp / Makeup + Compressor (Preamp nativo + reacomp-standalone.dll)
  -> 6. Brickwall Limiter (LoudMax64.dll via ChunkData fixado ou alternativa MIT Airwindows)
```

### Política de Obtenção e Licenciamento dos Plugins VST2 (Auditoria)
**O que são os VST2:** pequenos arquivos `.dll` de efeitos de áudio 64-bit carregados pelo Equalizer APO (como pedais digitais de estúdio).

Para manter **zero risco legal** (já que **ReaPlugs** e **LoudMax** são freeware proprietários que não permitem redistribuir suas DLLs dentro do nosso repositório/instalador, e **RNNoise** é GPLv3):
- **Nunca commitar nem embutir DLLs proprietárias no repositório/instalador do VoiceBox.**
- Durante o **Setup Guiado**, o VoiceBox baixa automaticamente dos **links oficiais e verificados** com validação criptográfica **SHA-256** antes de instalar localmente em `<EqualizerAPO>\VSTPlugins\voicebox\`:
  - **ReaPlugs (Gate + Compressor):** site oficial da **Cockos** (`reaper.fm/reaplugs`, criadora do REAPER).
  - **RNNoise (IA):** release oficial no GitHub (`github.com/werman/noise-suppression-for-voice`, baseado em Xiph.Org/Mozilla).
  - **Limiter:** `LoudMax64.dll` oficial (Thomas Mundt, com 2 blocos `ChunkData` pré-verificados para teto `-0.5 dB` e `-1.0 dB` com ISP) **ou** fallback 100% open-source MIT (`Airwindows` 64-bit VST2, caso o download/chunk do LoudMax apresente atrito na Fase 1).

### Guardiões Dinâmicos de Hardware
- **Sonda na Fase 1:** validar `nSamplesPerSec` e `nChannels` reais do QCY Heroad GT2 (dongle 2.4 GHz e USB-C).
- **Se `nSamplesPerSec != 48000`:** desabilitar automaticamente `RNNoise` (exibindo explicação honesta de limite do hardware, sem mandar o usuário escolher uma opção inexistente) e omitir/ajustar qualquer filtro EQ com `Fc >= 0.45 * nSamplesPerSec`.
- **Se `nChannels == 2`:** usar `rnnoise_stereo.dll` (ou downmix/espelhamento `Copy:`) para não deixar um canal sem tratamento.
- **Sonda de parâmetros VST2:** validar na Fase 1, diretamente contra os binários fixados de `reagate-standalone.dll` e `reacomp-standalone.dll`, os nomes exatos dos parâmetros, a curva `0..1` (ex: `Dry = -inf`, escala real de `Wet/Makeup`) e se cada DLL usa chave-valor ou `ChunkData`.

## Consequências
- **Positivas:** cadeia de ganho limpa (modo `Noite` não quebra o Gate), 100% legal e segura via SHA-256, imune a bugs de Nyquist e canais estéreo/mono.
- **Cuidados necessários:** o Setup Guiado inicial precisa de conexão à internet uma única vez para baixar os VST2 oficiais (~3–5 MB no total).
