# Pesquisa 03 — Cadeia DSP Vocal e Stack GUI em Rust

## 1. Ordem Recomendada da Cadeia DSP (Estilo Blue VO!CE)

Cada estágio afeta o seguinte — limpeza vem primeiro, dinâmica no meio e proteção no final:

1. **Supressão de Ruído por IA (RNNoise)** — *Opcional / Ligável*
   - Precisa do sinal mais cru possível antes de EQ ou compressão.
   - **Nota específica para QCY Heroad GT2:** o headset já possui **ENC por hardware** (sistema triplo de microfones). Aplicar RNNoise agressivo sobre o ENC físico pode deixar a voz "robotizada/submersa". Portanto, o controle `Redução de Ruído` deve ter modo leve/desligado por padrão quando o ENC do fone bastar.
2. **High-Pass Filter (HPF)** — *Nativo APO*
   - Remove graves de vibração da mesa, vento/respiração e ar-condicionado antes do Gate/Compressor.
3. **Noise Gate / Expander** — *VST2 (`reagate-standalone.dll`)*
   - Silencia cliques de teclado e ruído ambiente entre frases sem cortar inícios de palavras (hold + release suaves).
4. **Equalização Paramétrica (Subtrativa + Tonal)** — *Nativo APO*
   - Limpa "caixa/abafado" (250–450 Hz) e som anasalado típico de microfone boom de headset (800 Hz–1.5 kHz), enquanto adiciona corpo e presença.
5. **Compressor** — *VST2 (`reacomp-standalone.dll`)*
   - Nivela voz baixa e picos altos (ratio típico 2.5:1 a 4:1, attack 5–15 ms, release 80–150 ms).
6. **De-Esser (Opcional / Sibilância)** — *Integrado via EQ suave ou dinâmica*
   - Controla sons estridentes de "S"/"T" realçados pela compressão (4.5–6.5 kHz em voz masculina; 6.5–8.5 kHz em voz feminina).
7. **Brickwall Limiter** — *VST2 (`LoudMax64.dll` ou `GClip.dll`)*
   - Teto entre `-1.0 dB` e `-0.5 dB` garantindo zero distorção em gritos ou risadas.

---

## 2. Diferenças Acústicas: Voz Masculina vs. Voz Feminina

| Estágio / Banda | Voz Masculina | Voz Feminina | Objetivo |
| :--- | :--- | :--- | :--- |
| **High-Pass Filter** | `80–100 Hz` | `100–120 Hz` (até `140 Hz`) | Cortar ruído grave sem afinar a voz |
| **Corpo / Calor** | `110–180 Hz` (`+1 a +3 dB`) | `180–280 Hz` (`+1 a +2.5 dB`) | Peso e sensação de proximidade |
| **Abafado / Caixa** | `250–400 Hz` (`-2 a -4 dB`) | `300–500 Hz` (`-2 a -3 dB`) | Tirar som "de caixa" / embolado |
| **Anasalado (Headset)** | `800 Hz–1.2 kHz` (`-1.5 a -3 dB`) | `900 Hz–1.5 kHz` (`-1.5 a -3 dB`) | Suavizar timbre típico de cápsula boom |
| **Presença / Clareza** | `2.5–4 kHz` (`+1.5 a +3 dB`) | `3–5 kHz` (`+1 a +2 dB`, evitar pico em 3.5 kHz) | Nitidez de consoantes sobre jogos/calls |
| **Sibilância (De-Esser)** | `4.5–6.5 kHz` | `6.5–8.5 kHz` | Controlar "S"/"Ch" estridentes |
| **Brilho / Ar (High Shelf)** | `8–10 kHz` (`+1 a +2 dB`) | `8–12 kHz` (`+1.5 a +3 dB`) | Acabamento limpo de estúdio |
| **Compressor (Ratio)** | `3:1 – 4:1` | `2.5:1 – 3:1` | Controle de volume natural |

---

## 3. Captura Pós-APO e Teste de Voz em Rust (`cpal`)

- **Verificado:** no Windows 10/11, a captura via **WASAPI Shared Mode** (padrão do `cpal` em `device.build_input_stream`) **já recebe o áudio pós-Equalizer APO**.
- **Cuidados obrigatórios no `cpal`:**
  - Não usar `AUDCLNT_STREAMOPTIONS_RAW` (ignora APOs).
  - Não usar Modo Exclusivo (ignora APOs).
  - Usar o formato nativo compartilhado (`device.default_input_config()`, idealmente 48 kHz `f32`).
- **Medidor VU ao vivo:** dentro do callback do `cpal` (sem alocações/locks), calcular Peak e RMS em dBFS e publicar via `AtomicU32` (`f32::to_bits()`) para a UI ler a 30–60 FPS.
- **Por que "Gravar e Ouvir" é superior ao Sidetone ao vivo:**
  - Ida e volta WASAPI + RNNoise soma **35–60 ms** de latência, causando efeito *speech-jamming* (atrapalha falar).
  - Gravar **5–10 s** em um `Vec<f32>` na memória e reproduzir em loop permite avaliar com 100% de fidelidade exatamente o que sai no Discord/jogos.

---

## 4. Comparativo de Frameworks GUI em Rust no Windows

| Critério | **Tauri v2** *(Escolhido)* | `egui` / `eframe` | `iced` | `Slint` |
| :--- | :--- | :--- | :--- | :--- |
| **Tamanho do binário** | ~10–18 MB (usa WebView2 do Windows) | ~5–12 MB | ~8–15 MB | ~10–18 MB |
| **RAM aberta** | ~80–150 MB | ~15–30 MB | ~15–30 MB | ~10–25 MB |
| **RAM fechada na bandeja** | **~8–15 MB** *(destruindo a WebView ao fechar)* | ~10–20 MB | ~10–20 MB | ~10–15 MB |
| **Acabamento visual (Linear/Apple)** | **Excelente** (CSS, tipografia, animações, SVG) | Moderado (cara de ferramenta técnica) | Bom | Muito bom |
| **System Tray & Autostart** | **Nativo / oficial** (`tauri-plugin-autostart`) | Manual (`tray-icon` + thread wakeup) | Manual | Manual |
| **Licença** | MIT / Apache-2.0 | MIT / Apache-2.0 | MIT | GPLv3 / Comercial |

**Truque de eficiência no Tauri v2:** como o Equalizer APO roda independente no serviço de áudio do Windows, o app em bandeja não precisa manter a janela viva. Ao clicar no `X`, destruímos a janela WebView e mantemos apenas o processo Rust na bandeja (~8–15 MB RAM), recriando a janela sob demanda.
