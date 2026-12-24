# ADR-001 — Motor de Áudio via Equalizer APO (Sem Microfone Virtual)

- **Status:** Aceito (revisado após auditoria técnica)
- **Data:** 2026-12-24

## Contexto
Precisamos aplicar processamento vocal em tempo real (estilo Logitech Blue VO!CE) ao microfone do headset **QCY Heroad GT2** no Windows 10/11. O usuário definiu como requisito rígido **não criar um microfone virtual** (como VB-Cable), replicando o comportamento do Logitech G HUB que sobrepõe diretamente o microfone real.

## Alternativas Avaliadas
1. **Cabo de Áudio Virtual (`cpal` + VB-Cable):** rejeitada pelo requisito de não criar dispositivo virtual.
2. **Windows APO nativo escrito do zero (DLL COM em C++/Rust):** 100% autoral, porém alto risco de instabilidade no `audiodg.exe`, complexidade de registro/assinatura COM e manutenção frágil entre builds do Windows 11.
3. **Equalizer APO como motor subjacente + controlador em Rust (Escolhida):** motor open-source maduro há mais de 10 anos que injeta processamento diretamente no endpoint real de captura (`SFX/EFX`).

## Decisão
Usar o **Equalizer APO** instalado no microfone real do headset e construir o backend em Rust para gerar e atualizar atomicamente um arquivo dedicado (`config\voicebox\mic.txt`), incluído uma única vez **ao final** do `config.txt` via `Include: voicebox\mic.txt`.

### Invariantes Obrigatórias de Segurança (Auditoria)
1. **Isolamento total de escopo no `mic.txt`:** iniciar com `Device: {GUID}` + `Stage: capture` e **sempre** encerrar com `Device: all`, `Stage: post-mix capture` e `Channel: all` para jamais vazar estado de captura para regras de reprodução/fones.
2. **Escrita atômica NTFS sem duplo reload:** gravar temporário em pasta irmã **fora** de `config\` no mesmo volume NTFS (`<EqualizerAPO>\voicebox_tmp\mic.txt.tmp`, herdando `LOCAL SERVICE: Read`) e substituir via `MoveFileExW` com loop de retry (5 × 25 ms) contra `ERROR_SHARING_VIOLATION`.
3. **Setup UAC seguro em Windows PT-BR:** usar `ShellExecuteExW` (`SEE_MASK_NOCLOSEPROCESS`) passando o SID numérico do usuário atual (`GetTokenInformation`) e aplicando ACLs estritamente por SID (`*S-1-5-19` para `LOCAL SERVICE`, `*<user-sid>` para o usuário).
4. **Detecção real de integridade:** checar `ConfigPath`, CLSID do APO em `FxProperties`, ausência de `Disable_SysFx` (`{1da5d803-d492-4edd-8c23-e0c0ffee7f0e},5`), `DeviceState == ACTIVE` e rastrear `VID/PID` + `friendly_name` caso o usuário troque o dongle de porta USB.
5. **Verificação empírica de convivência com HEROAD Audio+:** inspecionar na Fase 1 se o driver da QCY/THX registra algum APO em `Capture\{GUID}\FxProperties`.
6. **Ciclo de saída e desinstalação limpos:** sair explicitamente pela bandeja escreve Bypass; desinstalar o app remove `Include: voicebox\mic.txt` e as pastas auxiliares (ver [ADR-005](ADR-005-distribuicao-e-auto-update.md)).

## Consequências
- **Positivas:** zero microfone virtual, zero conflito com fones/THX, processamento ativo com a janela fechada na bandeja e tolerância a trocas de porta USB e Windows Updates.
- **Cuidados necessários:** exige um passo único de setup elevado (Admin) e sonda prévia da taxa de amostragem/canais reais do QCY Heroad GT2 antes de gerar a cadeia DSP.
