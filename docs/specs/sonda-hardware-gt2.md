# Sonda Real de Hardware — QCY Heroad GT2

> **Data da coleta:** 2026-12-24  
> **Método:** inspeção somente-leitura das chaves de registro `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\MMDevices\Audio\Capture` no Windows *(GUIDs individuais e inventário pessoal de periféricos omitidos deste repositório público)*.

---

## 1. Formato Confirmado do Microfone (`Microfone (HEROAD GT2)`)

| Propriedade | Valor Detectado | Consequência Arquitetural |
| :--- | :--- | :--- |
| **Taxa de amostragem** | **`48000 Hz`** | **RNNoise (48 kHz) É suportado.** |
| **Canais** | **`1 ch` (mono)** | Usar `rnnoise_mono.dll` quando RNNoise estiver ativo. |
| **Profundidade de bits** | **`16-bit`** | Compatível com WASAPI Shared Mode (`f32` via `cpal`). |
| **Limite de Nyquist** | **`24000 Hz`** | Bandas `HS 9500 Hz` (masc.) e `HS 10500 Hz` (fem.) operam com folga. |

---

## 2. Múltiplos GUIDs Históricos Detectados

Foram observados **3 endpoints históricos distintos** para `Microfone (HEROAD GT2)` com GUIDs diferentes (todos em **`48000 Hz, 1 ch, 16-bit`**).

**Conclusão:** valida integralmente a decisão de persistir `VID/PID` + `friendly_name` além do `{GUID}` no `state.json` (ver [ADR-001](../decisoes/ADR-001-motor-audio-equalizer-apo.md)), pois trocas de porta USB ou modo de conexão geram novos GUIDs — e cada PC terá os seus próprios GUIDs descobertos dinamicamente em tempo de execução.

### Chaves de Registro Confirmadas (`Properties`)
- **Hardware ID independente de porta USB (`{80f111c3-b103-42e1-afb6-db7a6fa8be1f},0`):** `USB\VID_388E&PID_41B8&REV_0100&MI_00` (identificador de modelo `{4a82dc8f-2acc-466f-b11a-3fbf40a339a0},0`: `qcy_heroad_gt2`).
- **Flag `Disable_SysFx` (`{1da5d803-d492-4edd-8c23-e0c0ffee7f0e},5`):** encontrada com valor `0` em **`Properties`** (além de poder aparecer em `FxProperties` em alguns drivers). O backend Rust checa **ambas** (`FxProperties` OR `Properties`).

---

## 3. APO do Fabricante Detectado em `Capture\FxProperties`

Nos endpoints do `HEROAD GT2`, o driver/app oficial **HEROAD Audio+** registra um APO na captura:

- **`THX Spatial Audio`** (`{b725f130-47ef-101a-a5f1-02608c9eebac},10`)
- **`{d04e05a6-594b-4fb6-a80d-01af5eed7d1d},15 = {10152b6f-c735-4c8c-b77b-a827666a2d51}`** → `SWD\DRIVERENUM\{...}#THXAPO&...`
- Em um dos endpoints, também foi detectada referência ao `VocaEffectPack`.

> **Ação obrigatória na Fase 1B (quando Equalizer APO for instalado com UAC):**  
> Testar o `HEROAD GT2` conectado no `DeviceSelector.exe` com **`SFX/EFX`** tanto com **"Use original APO"** marcado quanto desmarcado, validando no `EqualizerAPO.log` e na gravação real se há conflito, distorção ou dupla filtragem com `THXAPO` / `VocaEffectPack`.

---

## 4. Múltiplos Microfones em PCs Típicos

Um PC Windows comum costuma expor vários endpoints de captura simultâneos (placas de captura, webcams USB, controles sem fio com microfone embutido, entradas onboard de áudio, etc.) — frequentemente em formatos mistos (`1 ch` e `2 ch`).

**Conclusão:** reforça a necessidade do seletor discreto de microfone no cabeçalho do VoiceBox para evitar processar um dispositivo de captura errado por engano.

---

## 5. Ferramentas do Ambiente (Status Inicial)

| Ferramenta | Status na Sonda | Fase |
| :--- | :--- | :--- |
| Git / GitHub CLI | Instalados | Concluído |
| Rust (`rustup`, toolchain GNU) | Instalado em user-space (zero UAC) | Fase 1A |
| Node.js v22 LTS (portable) | Instalado em user-space (zero UAC) | Fase 1A |
| **Visual Studio C++ Build Tools (MSVC)** | **Pendente (requer UAC)** | **Fase 1B** |
| **Equalizer APO** | **Pendente (requer UAC)** | **Fase 1B** |
