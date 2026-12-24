# Especificação — Presets e Parâmetros DSP

> Valores de referência calibrados para microfone boom de headset (**QCY Heroad GT2**). Serão validados empiricamente na **Fase 1** (sonda de hardware + mapeamento dos parâmetros VST2) e afinados na **Fase 2** com as vozes reais.

---

## 1. Ordem Oficial da Cadeia DSP (Ver ADR-003)

```text
1. High-Pass Filter (nativo APO, 0 ms)           -> corta graves/vibração antes do VAD e Gate
2. RNNoise (VST2 opcional, só se 48 kHz + Forte) -> recebe sinal cru sem ganho extra
3. Noise Gate (reagate-standalone.dll)           -> opera sobre ruído de fundo consistente
4. EQ Paramétrico (nativo APO, 0 ms)             -> limpa abafado/anasalado e modela timbre
5. Preamp (nativo) + Compressor (reacomp-standalone.dll) -> ganho e nivelamento vocal
6. Brickwall Limiter (LoudMax64.dll via ChunkData ou MIT Airwindows) -> teto final sem clipagem
```

### Guardiões Dinâmicos de Taxa de Amostragem e Canais
- **Regra de Nyquist:** qualquer banda EQ com `Fc >= 0.45 * sample_rate` é omitida automaticamente (ex: se o microfone operar a 16 kHz, Nyquist = 8 kHz, então `HS 9500/10500 Hz` é omitido sem gerar filtro inválido).
- **Regra do RNNoise:** se `sample_rate != 48000`, `RNNoise` é **forçadamente omitido** mesmo se o usuário selecionou `Forte` (degradando suavemente para Gate firme + aviso na UI).
- **Regra de Canais:** se `nChannels == 2`, usar `rnnoise_stereo.dll` (ou `Copy:` balanceado); se `nChannels == 1`, validar na Fase 1 o mapeamento mono nos VST2 estéreo (`reagate`/`reacomp`/`Limiter`).

---

## 2. Mapeamento dos 3 Controles Humanos (Salvos por Preset)

| Controle na UI | Valores | Tradução Técnica na Cadeia DSP |
| :--- | :--- | :--- |
| **Redução de Ruído** | `Off` / `Leve` / `Forte` | **Off:** sem RNNoise + Gate muito suave (`Thresh -56 dB`, `Hold 250 ms`, `Release 200 ms`).<br>**Leve *(padrão p/ GT2 com ENC)*:** **somente Gate suave** (sem RNNoise, evitando dupla filtragem com o ENC físico; `Thresh -48 dB`, `Hold 200 ms`, `Release 150 ms`).<br>**Forte:** **RNNoise ativo** (`vad_threshold = 80%`, `vad_grace_period = 200 ms`, somente se `48 kHz`) + Gate firme (`Thresh -42 dB`, `Hold 180 ms`, `Release 120 ms`). |
| **Graves / Corpo** | `-3` a `+3` (passo 1) | Offset de `±1.0 dB` na banda de **Corpo** (`140 Hz` masc. / `220 Hz` fem.). |
| **Clareza** | `-3` a `+3` (passo 1) | Offset de `±0.8 dB` na **Presença** (`3.2 kHz` masc. / `4.0 kHz` fem.) e `±0.5 dB` no **Brilho** (`9.5 / 10.5 kHz`, se abaixo do limite de Nyquist). |

---

## 3. Parâmetros Base dos Plugins de Dinâmica (Referência para Sonda Fase 1)

> **Atenção:** No `reagate-standalone.dll` e `reacomp-standalone.dll`, os valores no `mic.txt` são floats normalizados (`0.0..1.0`) e `Dry` deve ficar em `-inf` (`~3.16e-8`, nunca misturar sinal sem efeito), enquanto `Wet` no ReaComp vai até `+12 dB` (`1.0` = `+12 dB`, **não** `0 dB`!). A tabela de conversão exata dB/ms → float será extraída empiricamente na Fase 1 via sonda VST2.

### ReaGate (base comum)
- `Attack`: `5 ms` | `Pre-open`: `5 ms` | `Hipass`: `90 Hz` (detector) | `Hysteresis`: `-4 dB` | `RMS size`: `5 ms` | `Dry`: `-inf` | `Wet`: `0 dB`
- `Thresh` / `Hold` / `Release`: definidos pelo nível de `Redução de Ruído` (`Off` / `Leve` / `Forte`).

### ReaComp (base comum)
- `Knee`: `3.0 dB` | `RMS size`: `5 ms` | `Dry`: `-inf` | `Auto Make-Up`: `Off` (ganho controlado explicitamente via `Preamp` + `Wet`)

---

## 4. Presets Calibrados — Base Voz Masculina

| Parâmetro | `Limpo` | `Broadcast` | `Clareza` | `Noite` |
| :--- | :--- | :--- | :--- | :--- |
| **Redução de Ruído (padrão)** | `Leve` | `Leve` | `Leve` | `Forte` *(compensa ganho alto)* |
| **1. High-Pass (`HP`)** | `85 Hz` | `80 Hz` | `100 Hz` | `90 Hz` |
| **4. Corpo (`PK 140 Hz`, `Q 1.0`)** | `+0.5 dB` | `+3.0 dB` | `0.0 dB` | `+1.0 dB` |
| **4. Corte Abafado (`PK 320 Hz`, `Q 1.8`)** | `-2.0 dB` | `-3.5 dB` | `-2.5 dB` | `-2.5 dB` |
| **4. Corte Anasalado (`PK 1000 Hz`, `Q 2.0`)** | `-1.5 dB` | `-2.0 dB` | `-2.0 dB` | `-1.5 dB` |
| **4. Presença (`PK 3200 Hz`, `Q 1.4`)** | `+1.0 dB` | `+2.0 dB` | `+3.0 dB` | `+2.0 dB` |
| **4. Sibilância (`PK 5500 Hz`, `Q 3.0`)** | `0.0 dB` | `-1.5 dB` | `-1.0 dB` | `-1.0 dB` |
| **4. Brilho (`HS 9500 Hz`, `Q 0.71`)** | `+0.5 dB` | `+2.0 dB` | `+1.5 dB` | `+1.0 dB` |
| **5. Preamp (pós-Gate/EQ)** | `0.0 dB` | `+1.5 dB` | `+0.5 dB` | `+5.5 dB` |
| **5. ReaComp (`Thresh` / `Ratio` / `Atk` / `Rel` / `Makeup`)** | `-20 dB` / `2.5:1` / `12ms` / `120ms` / `+1.5 dB` | `-22 dB` / `4.0:1` / `8ms` / `100ms` / `+3.0 dB` | `-20 dB` / `3.5:1` / `5ms` / `90ms` / `+2.0 dB` | `-28 dB` / `4.5:1` / `6ms` / `140ms` / `+3.5 dB` |
| **6. Limiter (Teto / ISP)** | `-1.0 dB` | `-0.5 dB` | `-1.0 dB` | `-1.0 dB` |

---

## 5. Presets Calibrados — Base Voz Feminina

| Parâmetro | `Limpo` | `Broadcast` | `Clareza` | `Noite` |
| :--- | :--- | :--- | :--- | :--- |
| **Redução de Ruído (padrão)** | `Leve` | `Leve` | `Leve` | `Forte` *(compensa ganho alto)* |
| **1. High-Pass (`HP`)** | `110 Hz` | `105 Hz` | `130 Hz` | `115 Hz` |
| **4. Corpo (`PK 220 Hz`, `Q 1.1`)** | `+0.5 dB` | `+2.2 dB` | `0.0 dB` | `+1.0 dB` |
| **4. Corte Abafado (`PK 400 Hz`, `Q 1.8`)** | `-2.0 dB` | `-3.0 dB` | `-2.5 dB` | `-2.0 dB` |
| **4. Corte Anasalado (`PK 1200 Hz`, `Q 2.0`)** | `-1.5 dB` | `-2.0 dB` | `-2.0 dB` | `-1.5 dB` |
| **4. Presença (`PK 4000 Hz`, `Q 1.5`)** | `+1.0 dB` | `+1.8 dB` | `+2.5 dB` | `+2.0 dB` |
| **4. Sibilância (`PK 7500 Hz`, `Q 3.0`)** | `0.0 dB` | `-2.0 dB` | `-1.5 dB` | `-1.5 dB` |
| **4. Brilho (`HS 10500 Hz`, `Q 0.71`)** | `+1.0 dB` | `+2.5 dB` | `+2.0 dB` | `+1.5 dB` |
| **5. Preamp (pós-Gate/EQ)** | `0.0 dB` | `+1.5 dB` | `+0.5 dB` | `+5.5 dB` |
| **5. ReaComp (`Thresh` / `Ratio` / `Atk` / `Rel` / `Makeup`)** | `-20 dB` / `2.5:1` / `12ms` / `120ms` / `+1.5 dB` | `-22 dB` / `3.2:1` / `10ms` / `110ms` / `+2.5 dB` | `-20 dB` / `3.0:1` / `6ms` / `90ms` / `+2.0 dB` | `-28 dB` / `4.0:1` / `8ms` / `140ms` / `+3.5 dB` |
| **6. Limiter (Teto / ISP)** | `-1.0 dB` | `-0.5 dB` | `-1.0 dB` | `-1.0 dB` |

---

## 6. Modo Bypass ("Desligado" ou ao clicar em `Sair` na Bandeja)

```text
# VoiceBox — processamento desativado (Bypass)
```
