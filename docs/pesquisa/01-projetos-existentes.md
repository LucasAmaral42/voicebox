# Pesquisa 01 — Projetos Existentes e Lições de UX

## 1. Frontends e Utilitários para Equalizer APO

| Projeto | Stack | Foco | Pontos Fortes | Limitações / Reclamações Comuns |
| :--- | :--- | :--- | :--- | :--- |
| **Peace Equalizer** | AutoIt | EQ geral (saída/entrada) | Muito completo, AutoEQ, bandeja | Interface datada e sobrecarregada; sobrescreve `config.txt` inteiro e frequentemente quebra setups com fone + microfone simultâneos. |
| **HeSuVi** | AutoIt | Surround virtual (fones) | Mostra o valor de um frontend focado em uma única tarefa sobre o APO | Apenas para saída de fones. |
| **EACS** (`psidex/EACS`) | C# / .NET | Troca de perfis na bandeja | Troca com 1 clique via System Tray | Sem controles de microfone, sem teste de voz, sem setup guiado. |
| **EQ-Switch** (`matejarh/EQ-Switch`) | C++ / ImGui | Troca de perfis + VU | Visual moderno e VU meter ao vivo | Focado em saída/EQ genérico, não em cadeia vocal estilo Blue VO!CE. |
| **Equalizer-APO-Profile-Switcher** | C# | Troca via `Include:` | Padrão limpo usando `Include:` | Apenas alternador de arquivos de texto. |

## 2. Alternativas Open-Source ao Blue VO!CE (e Projetos em Rust)

| Projeto | Stack | Abordagem de Áudio | Destaques de UX |
| :--- | :--- | :--- | :--- |
| **Easy MIC Booster** (`SeiyaFunaokaJP/Easy-MIC-Booster`) | **Rust** | **VB-CABLE (virtual)** | GUI + bandeja, RNNoise/DeepFilterNet3, gate visual com medidor ao vivo, EQ, compressor e limiter. |
| **Olive** (`Zaytoonic/Olive`) | Windows nativo | **VB-CABLE (virtual)** | DeepFilterNet3, gate com detecção de voz, presets, atalhos globais e **gravação + reprodução de teste**. |
| **MicMaster** (`BarryAllen53/micmaster`) | Desktop | **Virtual Cable** | Cadeia completa de estúdio (IA + gate + EQ dinâmico + compressor + limiter). |
| **Equinox** (`visiuun/equinox`) | **Rust** | Sistema Windows | Gerenciamento por dispositivo, tema escuro minimalista, automação. |
| **Wublet** (`theonlyasdk/wublet`) | **Rust + Tauri** | Áudio de saída | Mostra a viabilidade de Tauri + Rust em apps leves de áudio no Windows. |
| **Stack da Comunidade Reddit** (`r/microphone`) | Equalizer APO + VST2 | **Microfone real (APO)** | Padrão ouro de qualidade: `rnnoise_mono.dll` + ReaPlugs (`reagate`, `reacomp`) + `LoudMax64.dll` + EQ nativo do APO. |

## 3. Lacuna Identificada no Mercado

Não existe hoje um controlador moderno, leve e em **Rust** voltado especificamente para **microfone direto no Equalizer APO** (sem cabo virtual) com foco em **simplicidade extrema para uso diário**.

## 4. Principais Lições de UX Adotadas no Nosso Projeto

1. **Nunca sobrescrever o `config.txt` inteiro:** evitar o principal defeito do Peace EQ usando um único `Include:` escopado ao microfone.
2. **Teste de voz "Gravar e Ouvir" (como Blue VO!CE e Olive):** evita o atraso desconfortável (speech-jamming) de ouvir a própria voz ao vivo no Windows.
3. **Controles humanos em vez de jargão técnico:** esconder Hz, Q, Ratio e Threshold atrás de presets prontos + 3 controles simples (`Redução de Ruído`, `Graves / Corpo`, `Clareza`).
4. **Calibração distinta por Base Vocal:** presets genéricos de "Broadcast" deixam vozes graves abafadas e vozes agudas estridentes; separar a curva base por Base Vocal (`Masculina` / `Feminina`) resolve isso desde o primeiro clique.
5. **Prevenção de falhas silenciosas do Equalizer APO:** orientar/verificar 48 kHz (obrigatório para RNNoise), SFX/EFX, Audio Enhancements ativo e Modo Exclusivo desativado.
