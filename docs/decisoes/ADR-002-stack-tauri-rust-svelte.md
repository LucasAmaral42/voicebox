# ADR-002 — Stack de Interface: Tauri v2 + Rust + Svelte 5 + Tailwind CSS

- **Status:** Aceito (revisado após auditoria técnica)
- **Data:** 2026-12-24

## Contexto
O aplicativo precisa ser:
- **Leve em segundo plano** para não impactar FPS em jogos (~0% CPU, 0% GPU/VRAM na bandeja).
- **Visualmente refinado** — tema escuro ultra minimalista estilo **Linear (`linear.app`) / Apple**, em PT-BR, agradável para uso diário sem complicação.
- **Fácil de distribuir e atualizar** entre PCs separados (instalador Windows nativo + auto-update).
- Integrado nativamente ao Windows (**System Tray**, **Auto-start** minimizado, Core Audio / `cpal`, Registro e manipulação atômica de arquivos).

## Alternativas Avaliadas
1. **`egui` / `eframe` (Rust puro):** binário único ~8 MB, porém exige muito esforço manual para estética refinada estilo Linear/Apple e não possui auto-updater nem instalador oficial.
2. **`GPUI` + `gpui-component` (Rust puro, usado no Discord Phoenix / Zed):** 100% nativo em DirectX 11, excelente para apps abertos o tempo todo, porém ainda pré-1.0, build dev pesado (5–10+ GB em `target/`), sem System Tray/Auto-updater nativos e sem benefício prático para um utilitário que fica fechado na bandeja 99% do tempo.
3. **`Tauri v2` + React:** excelente ecossistema, mas adiciona overhead de Virtual DOM sem necessidade para uma tela única compacta.
4. **`Tauri v2` + Svelte 5 + TypeScript + Tailwind CSS (Escolhida):** usa o WebView2 já presente no Windows 10/11 (~8–15 MB instalado), Svelte compila para JS direto sem Virtual DOM (RAM aberta ~60–110 MB incluindo base do WebView2; **~8–15 MB na bandeja** com janela destruída), System Tray + Autostart + Auto-Updater oficiais e máxima velocidade de desenvolvimento visual.

## Decisão
Adotar **Tauri v2** com:
- **Backend (Rust):** `cpal` (VU meter + teste gravar/ouvir pós-APO), `windows` (Core Audio GUID/VID/PID/Mute/Format + Registro APO + `ShellExecuteExW` + SIDs), `serde`/`serde_json`, `tauri-plugin-single-instance`, `tauri-plugin-autostart`, `tauri-plugin-updater` e System Tray nativo.
- **Frontend (dentro do Tauri v2):** **Svelte 5 + TypeScript + Tailwind CSS** (via Vite) + `lucide-svelte`. Frontend **100% stateless**, hidratado a cada abertura por um único `invoke("get_app_state")`.

### Contratos Arquiteturais Obrigatórios (Auditoria)
1. **Boot 100% silencioso (`"windows": []`):** nenhuma janela declarada estaticamente em `tauri.conf.json`. Com `--minimized` (via `tauri-plugin-autostart`), o app cria apenas o System Tray — **zero processos `msedgewebview2.exe` no boot**.
2. **Single-Instance + Subcomandos Elevados:** interceptar `--elevated-setup` e `--uninstall-cleanup` no topo de `main()`, **antes** de inicializar `tauri::Builder` / `tauri-plugin-single-instance` (que deve ser o primeiro plugin registrado nas execuções normais, recriando/focando a janela via helper compartilhado `open_or_recreate_main_window`).
3. **Destruição segura da WebView (`ExitRequested`):** manter `allow_exit: AtomicBool`. Só chamar `api.prevent_exit()` quando `code.is_none() && !allow_exit`. Marcar `allow_exit = true` no `Sair` da bandeja e no hook `on_before_exit` do `tauri-plugin-updater` (para não travar atualizações NSIS). Fixar `wry >= 0.57.4` e usar `.disable_drag_drop_handler()` no `WebviewWindowBuilder` para evitar vazamento COM de `IDropTarget`.
4. **Ciclo de vida do `cpal` (`!Send`) e Privacidade:** isolar `cpal::Stream` em uma **worker thread dedicada** controlada por canal `mpsc` (exportando VU via `AtomicU32`), **ativa somente enquanto a janela está aberta** e encerrada imediatamente ao fechar para a bandeja (evita o ícone laranja permanente de "microfone em uso" no Windows 11 e economiza bateria do fone). Tratar `AUDCLNT_E_DEVICE_INVALIDATED` com reconexão automática e fazer upmix/resample mono → estéreo/7.1 na reprodução do teste.

## Consequências
- **Positivas:** estética profissional estilo Linear/Apple com código enxuto, instalador Windows (~10 MB) e auto-update em 1 clique (ver [ADR-005](ADR-005-distribuicao-e-auto-update.md)), consumo desprezível em jogos.
- **Cuidados necessários:** requer Node.js + Rust toolchain no ambiente de desenvolvimento (o PC final recebe apenas o instalador nativo, sem Node nem Rust).
