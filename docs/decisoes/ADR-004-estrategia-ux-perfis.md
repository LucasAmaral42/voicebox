# ADR-004 — Estratégia de UX, Minimalismo e Faseamento de Perfis

- **Status:** Aceito (revisado após auditoria técnica)
- **Data:** 2026-12-24

## Contexto
O app será usado no dia a dia por Lucas e por sua namorada, **cada um no seu próprio computador** — exigindo fricção próxima de zero e interface intuitiva sem jargões de engenharia de áudio. Como não compartilham o mesmo PC, a v1 foca em **1 único perfil local** para validar todo o motor de áudio e a qualidade vocal antes de adicionar gestão de múltiplos perfis.

## Decisão
1. **Estética:** Interface em **Português (PT-BR)** com tema escuro ultra minimalista (**estilo Linear / Apple**) — fundo grafite profundo, superfícies sutis com bordas de 1 px, tipografia limpa e visual livre de poluição.
2. **Simplicidade de controles na tela principal (v1 com perfil único):**
   - **Seletor discreto de microfone** no cabeçalho (`QCY Heroad GT2 · 48 kHz ▾`) + menu `⋯` (Autostart, Refazer setup, Copiar diagnóstico, Verificar atualizações) + **botão Ligar/Desligar**.
   - **Barra VU ao vivo** (ativa apenas com a janela aberta) + estados claros de diagnóstico (headset desligado, mic mutado, taxa ≠ 48 kHz, APO desvinculado).
   - **Seletor discreto de Base Vocal (`Masculina` | `Feminina`)** para calibrar as frequências corretamente em cada PC.
   - **4 presets de 1 clique:** `Limpo`, `Broadcast`, `Clareza` e `Noite`.
   - **Apenas 3 controles humanos opcionais:** `Redução de Ruído`, `Graves / Corpo` e `Clareza` — **memorizados separadamente para cada preset** (com botão `Restaurar` para o preset atual).
3. **Teste de voz "Gravar e Ouvir" (simples e honesto na v1):**
   - Grava **6 segundos** pós-APO via `cpal` (WASAPI Shared Mode) e reproduz em loop com upmix/resample para o fone padrão.
   - Como o áudio já foi gravado pós-APO, qualquer alteração de preset ou slider durante o loop exibe um aviso discreto (*"Regrave para ouvir a alteração"*). Para comparar com a voz original, basta desligar o botão principal e regravar.
4. **Comportamento da Bandeja do Windows (System Tray):**
   - **Clique esquerdo:** abre/recria a janela principal.
   - **Clique direito:** menu nativo com Presets, Ligar/Desligar, Abrir e **`Sair`**.
   - **Semântica explícita do `Sair`:** clicar em `Sair` no menu da bandeja **desliga automaticamente o processamento (escreve Bypass no `mic.txt`)** antes de encerrar o processo. Já fechar a janela no `X` apenas minimiza para a bandeja mantendo o efeito ativo.
5. **Dica pós-setup de convivência (Discord / Windows):**
   - Ao finalizar o Setup Guiado, exibir um card simples recomendando desativar **Krisp / Supressão de Ruído** e **Controle Automático de Ganho (AGC)** no Discord (e Modo Exclusivo no Windows) para evitar dupla filtragem ou voz robotizada.
6. **Faseamento de perfis:**
   - **v1:** 1 único perfil local por PC.
   - **v1.1 (após validação completa da v1):** adicionar **múltiplos perfis** (criar, renomear, editar cor/base vocal, excluir e alternar rapidamente pela tela ou bandeja).

## Consequências
- **Positivas:** curva de aprendizado imediata nos dois PCs, comportamento 100% previsível ao sair pela bandeja, sem surpresas no teste de voz e proteção contra conflito com Krisp/AGC do Discord.
- **Cuidados necessários:** modelar o `state.json` já como array `profiles` (com `preset_overrides` por preset) desde a v1 para evitar migrações na v1.1.
