# Pesquisa 02 — Arquitetura Técnica: Equalizer APO e VST2 via Rust

## 1. Resolução de Configuração, `Include:` e Hot-Reload

- O Equalizer APO lê o diretório de configuração na chave de registro `REG_SZ`:
  `HKLM\SOFTWARE\EqualizerAPO\ConfigPath` (padrão: `C:\Program Files\EqualizerAPO\config`).
- O ponto de entrada é `config.txt`. A diretiva `Include: <caminho>` carrega arquivos externos inline.
- **Padrão seguro (não destrutivo):** adicionar uma única linha no `config.txt` durante o setup:
  ```text
  Include: voicebox\mic.txt
  ```
- **Monitoramento de arquivos (`FilterEngine.cpp`):**
  - Usa `FindFirstChangeNotification` / `FindNextChangeNotification` na árvore de `ConfigPath`.
  - **Regra crítica:** o hot-reload só é confiável quando o arquivo incluído está **dentro de `ConfigPath`** (ou subpasta).
  - Filtros nativos (`Preamp:`, `Filter:`) fazem crossfade suave sem estalos.
  - Filtros `VSTPlugin:` são destruídos e recriados a cada recarregamento — por isso é obrigatório aplicar **debounce (150–300 ms)** ou salvar ao soltar o slider, e nunca reescrever o arquivo se o conteúdo não mudou.

### Escrita Atômica Obrigatória em Rust
Nunca abrir `mic.txt` em modo truncate-and-write direto (o `audiodg.exe` reage no primeiro evento e pode ler o arquivo pela metade ou falhar com `ERROR_SHARING_VIOLATION`). Sempre:
1. Gravar o conteúdo completo em `mic.txt.tmp` **na mesma pasta**.
2. Fazer `flush` e fechar o handle.
3. Substituir atomicamente via `MoveFileExW(..., MOVEFILE_REPLACE_EXISTING)` (crates `tempfile` ou `atomic-write-file`).

---

## 2. Seleção Estrita do Microfone (`Device:` e `Stage:`)

```text
Device: {abcca318-826a-4902-93ca-09cb416531e3}
Stage: capture

Preamp: 0 dB
Filter: ON HP Fc 85 Hz
# ... filtros nativos + VST2 ...

Device: all
```

- **Como obter o `{GUID}` em Rust:** consultar Windows Core Audio (`IMMDevice::GetId()`), que retorna `{0.0.1.00000000}.{GUID}`. Remover o prefixo `{0.0.1.00000000}.` e gravar apenas `Device: {GUID}`. Isso imuniza a configuração contra renomeações ou nomes duplicados.
- **`Stage: capture`:** explicita o estágio de captura (microfones só possuem `capture`).
- **`Device: all` no final:** obrigatório para restaurar o escopo e não interferir em nenhuma outra regra do `config.txt` (ex: fones).

---

## 3. Instalação e Detecção do APO no Endpoint

- O instalador NSIS do Equalizer APO aceita `/S` (instalação silenciosa), mas **não vincula o APO a nenhum microfone**.
- Nem o antigo `Configurator.exe` nem o novo `DeviceSelector.exe` (v1.4+) possuem flags CLI para habilitar dispositivos headless.
- **Estratégia recomendada:**
  1. Verificar via Registro se o CLSID do Equalizer APO (`{EC1CC9CE-FAED-4822-828A-82A81A6F018F}`) está presente em:
     `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\MMDevices\Audio\Capture\{GUID}\FxProperties`.
  2. Se ausente, abrir `DeviceSelector.exe` (ou `Configurator.exe` como fallback) elevado e guiar o usuário visualmente para marcar o microfone do QCY Heroad GT2 na aba **Capture devices** (usando **SFX/EFX**) e reiniciar o serviço `Audiosrv`.
- **Atenção a Windows Updates (ex: Win 11 24H2):** atualizações do Windows ou do driver podem limpar `FxProperties` ou desligar *Audio Enhancements* silenciosamente. Verificar o registro na inicialização protege o usuário.

---

## 4. Sintaxe `VSTPlugin:` e Matriz de Plugins 64-bit Gratuitos

O Equalizer APO suporta apenas **VST 2.4 de 64 bits (`.dll`)** — não suporta VST3 nem DLLs 32-bit.

| Função | Plugin / Motor | Formato no `mic.txt` | Estabilidade | Observações para Geração em Rust |
| :--- | :--- | :--- | :--- | :--- |
| **HPF, EQ, Pré-amp** | **Nativo do Equalizer APO** | Texto simples (`Filter:`, `Preamp:`) | Máxima (0 ms) | Sempre preferir nativo para EQ estático; transição sem cliques. |
| **Redução de Ruído IA** | **werman/noise-suppression-for-voice** (`rnnoise_mono.dll`) | `ChunkData` (JUCE `VC2!` XML em Base64) | Muito boa (**exige 48 kHz**) | Fácil de gerar nativamente em Rust! Usar DLL **mono** para microfones mono. |
| **Noise Gate** | **ReaPlugs** (`reagate-standalone.dll`) | Pares chave-valor legíveis (`Thresh`, `Hold`, `Attack`, `Release`, `Hipass`, `Pre-open`, `Wet`) | Muito boa | Usar versão standalone; calibrar curva não linear dos floats `0..1` uma única vez. |
| **Compressor** | **ReaPlugs** (`reacomp-standalone.dll`) | Pares chave-valor legíveis (`Thresh`, `Ratio`, `Attack`, `Release`, `Knee`, `Wet`) | Muito boa | Mesmo padrão do ReaGate. Alternativa simples: `GVST` (`GGate`, `GComp`). |
| **Limiter** | **LoudMax** (`LoudMax64.dll`) ou **GVST** (`GClip.dll`) | `ChunkData` ou chave-valor | Muito boa (~1.25 ms) | Protege contra clipagem digital. |

### Formato Binário Verificado do `ChunkData` do RNNoise
O `rnnoise_mono.dll` usa o formato determinístico `copyXmlToBinary` do JUCE:
1. Bytes `0..4`: assinatura ASCII `"VC2!"` (`0x56, 0x43, 0x32, 0x21`)
2. Bytes `4..8`: `u32` little-endian = comprimento em bytes da string XML UTF-8 (sem o NUL final)
3. Bytes `8..(8 + len)`: XML UTF-8:
   ```xml
   <?xml version="1.0" encoding="UTF-8"?> <RNNoise><PARAM id="vad_grace_period" value="200.0"/><PARAM id="vad_retroactive_grace_period" value="0.0"/><PARAM id="vad_threshold" value="85.0"/></RNNoise>
   ```
   *(Validar no binário exato empacotado se `vad_threshold` usa escala `0..100` ou `0..1`.)*
4. Byte final: `0x00` (NUL).
5. Codificar todo o buffer em Base64 e emitir `VSTPlugin: Library "..." ChunkData "<base64>"`.

### Saída de Emergência para Qualquer VST2 com `ChunkData` Opaco
Se um plugin (como `LoudMax64.dll`) exigir `ChunkData` opaco, um pequeno utilitário auxiliar 64-bit pode carregar a DLL (`LoadLibraryW` -> `VSTPluginMain` -> `effOpen` -> `setParameter` -> `effGetChunk`) e exportar o Base64 exato.

---

## 5. Armadilhas Críticas do Windows

1. **Permissão de `NT AUTHORITY\LOCAL SERVICE` (Crítico):**
   - `audiodg.exe` roda como `LOCAL SERVICE` e **não consegue ler `%APPDATA%` nem `Documents`**.
   - Por outro lado, o app Rust sem elevação não pode escrever em `C:\Program Files\EqualizerAPO\config` por padrão.
   - **Solução limpa:** durante o setup único elevado (Admin), criar `C:\Program Files\EqualizerAPO\config\voicebox\`, conceder permissão **Modify** ao usuário atual (mantendo herança de **Read** para `LOCAL SERVICE`), e salvar os `.dll` VST2 em pasta legível por `LOCAL SERVICE` (ex: `C:\Program Files\EqualizerAPO\VSTPlugins\voicebox\`).
2. **Taxa de amostragem 48 kHz:** RNNoise exige **48000 Hz**. O app deve consultar `IAudioClient::GetMixFormat` e alertar caso o microfone esteja em 44.1 kHz ou outro valor.
3. **Modo Exclusivo e Windows Voice Clarity:** ambos podem contornar o APO; o setup deve instruir a mantê-los desativados no endpoint do microfone.
4. **Logs de diagnóstico:** ativar `HKLM\SOFTWARE\EqualizerAPO\EnableTrace = "true"` grava logs em `C:\Windows\ServiceProfiles\LocalService\AppData\Local\Temp\EqualizerAPO.log`.
