<script lang="ts">
  import type { CaptureEndpointInfo } from '../types';

  interface Props {
    enabled: boolean;
    activeEndpoint: CaptureEndpointInfo | null;
    endpoints: CaptureEndpointInfo[];
    autostartEnabled: boolean;
    onToggleEnabled: () => void;
    onSelectDevice: (guid: string) => void;
    onToggleAutostart: () => void;
    onOpenSetup: () => void;
    onCopyDiagnostics: () => void;
    onCheckUpdates: () => void;
  }

  let {
    enabled,
    activeEndpoint,
    endpoints,
    autostartEnabled,
    onToggleEnabled,
    onSelectDevice,
    onToggleAutostart,
    onOpenSetup,
    onCopyDiagnostics,
    onCheckUpdates,
  }: Props = $props();

  let menuOpen = $state(false);
  let deviceMenuOpen = $state(false);

  const sampleRateLabel = $derived(
    activeEndpoint
      ? `${Math.round(activeEndpoint.sample_rate_hz / 1000)} kHz`
      : 'Sem microfone',
  );

  const statusDotClass = $derived.by(() => {
    if (!activeEndpoint || !activeEndpoint.is_active) return 'bg-[#EF4444]';
    if (!enabled) return 'bg-[#8E929B]';
    if (!activeEndpoint.apo_installed || activeEndpoint.disable_sysfx) {
      return 'bg-[#F59E0B]';
    }
    return 'bg-[#22C55E]';
  });

  function closeMenus() {
    menuOpen = false;
    deviceMenuOpen = false;
  }

  function handleWindowClick() {
    if (menuOpen || deviceMenuOpen) {
      closeMenus();
    }
  }
</script>

<svelte:window onclick={handleWindowClick} />

<header class="relative z-30 pb-3 border-b border-white/[0.08]">
  <div class="flex items-center justify-between gap-2">
    <div class="flex items-center gap-2 min-w-0">
      <span
        class={`h-2 w-2 rounded-full shrink-0 transition-colors ${statusDotClass}`}
      ></span>
      <h1 class="text-[14px] font-semibold tracking-[-0.015em] text-[#F5F5F7]">
        VoiceBox
      </h1>
    </div>

    <div class="flex items-center gap-2 shrink-0">
      <!-- Menu overflow ⋯ -->
      <div class="relative">
        <button
          type="button"
          aria-label="Mais opções"
          class="flex h-7 w-7 items-center justify-center rounded-md border border-transparent text-[#8E929B] transition-colors hover:border-white/[0.08] hover:bg-[#14161A] hover:text-[#F5F5F7]"
          onclick={(e) => {
            e.stopPropagation();
            deviceMenuOpen = false;
            menuOpen = !menuOpen;
          }}
        >
          <svg
            class="h-4 w-4"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="1.8"
            stroke-linecap="round"
            stroke-linejoin="round"
          >
            <circle cx="5" cy="12" r="1" />
            <circle cx="12" cy="12" r="1" />
            <circle cx="19" cy="12" r="1" />
          </svg>
        </button>

        {#if menuOpen}
          <div
            role="menu"
            tabindex="-1"
            class="absolute right-0 top-8 z-40 w-56 rounded-lg border border-white/[0.1] bg-[#14161A] p-1 shadow-2xl shadow-black/60"
            onclick={(e) => e.stopPropagation()}
            onkeydown={(e) => {
              if (e.key === 'Escape') menuOpen = false;
            }}
          >
            <button
              type="button"
              class="flex w-full items-center justify-between rounded-md px-2.5 py-1.5 text-left text-[12px] text-[#F5F5F7] transition-colors hover:bg-white/[0.06]"
              onclick={() => {
                menuOpen = false;
                onToggleAutostart();
              }}
            >
              <span>Iniciar com o Windows</span>
              <span class={autostartEnabled ? 'text-[#22C55E]' : 'text-[#8E929B]'}>
                {autostartEnabled ? '✓' : '—'}
              </span>
            </button>
            <button
              type="button"
              class="flex w-full items-center rounded-md px-2.5 py-1.5 text-left text-[12px] text-[#F5F5F7] transition-colors hover:bg-white/[0.06]"
              onclick={() => {
                menuOpen = false;
                onOpenSetup();
              }}
            >
              Refazer setup do microfone
            </button>
            <button
              type="button"
              class="flex w-full items-center rounded-md px-2.5 py-1.5 text-left text-[12px] text-[#F5F5F7] transition-colors hover:bg-white/[0.06]"
              onclick={() => {
                menuOpen = false;
                onCopyDiagnostics();
              }}
            >
              Copiar diagnóstico
            </button>
            <div class="my-1 border-t border-white/[0.06]"></div>
            <button
              type="button"
              class="flex w-full items-center rounded-md px-2.5 py-1.5 text-left text-[12px] text-[#8E929B] transition-colors hover:bg-white/[0.06] hover:text-[#F5F5F7]"
              onclick={() => {
                menuOpen = false;
                onCheckUpdates();
              }}
            >
              Verificar atualizações
            </button>
          </div>
        {/if}
      </div>

      <!-- Toggle principal Ativo / Desligado -->
      <button
        type="button"
        role="switch"
        aria-checked={enabled}
        class={`inline-flex items-center gap-2 rounded-full border px-2.5 py-1 text-[11px] font-medium transition-all ${
          enabled
            ? 'border-[#3B82F6]/40 bg-[#3B82F6]/15 text-[#F5F5F7]'
            : 'border-white/[0.1] bg-[#14161A] text-[#8E929B] hover:text-[#F5F5F7]'
        }`}
        onclick={onToggleEnabled}
      >
        <span>{enabled ? 'Ativo' : 'Desligado'}</span>
        <span
          class={`relative inline-flex h-3.5 w-6 items-center rounded-full transition-colors ${
            enabled ? 'bg-[#3B82F6]' : 'bg-white/[0.16]'
          }`}
        >
          <span
            class={`h-2.5 w-2.5 rounded-full bg-white shadow transition-transform ${
              enabled ? 'translate-x-3' : 'translate-x-0.5'
            }`}
          ></span>
        </span>
      </button>
    </div>
  </div>

  <!-- Seletor discreto de microfone -->
  <div class="relative mt-1.5">
    <button
      type="button"
      class="inline-flex max-w-full items-center gap-1.5 rounded px-1 py-0.5 -ml-1 text-[11.5px] text-[#8E929B] transition-colors hover:bg-white/[0.04] hover:text-[#F5F5F7]"
      onclick={(e) => {
        e.stopPropagation();
        menuOpen = false;
        deviceMenuOpen = !deviceMenuOpen;
      }}
    >
      <span class="truncate">
        {activeEndpoint ? activeEndpoint.friendly_name : 'Nenhum microfone selecionado'}
      </span>
      <span class="text-white/25">·</span>
      <span class="tabular-nums shrink-0">{sampleRateLabel}</span>
      <svg
        class={`h-3 w-3 shrink-0 transition-transform ${deviceMenuOpen ? 'rotate-180' : ''}`}
        viewBox="0 0 24 24"
        fill="none"
        stroke="currentColor"
        stroke-width="2"
        stroke-linecap="round"
        stroke-linejoin="round"
      >
        <path d="m6 9 6 6 6-6" />
      </svg>
    </button>

    {#if deviceMenuOpen}
      <div
        role="listbox"
        tabindex="-1"
        class="absolute left-0 top-6 z-40 w-full rounded-lg border border-white/[0.1] bg-[#14161A] p-1 shadow-2xl shadow-black/60"
        onclick={(e) => e.stopPropagation()}
        onkeydown={(e) => {
          if (e.key === 'Escape') deviceMenuOpen = false;
        }}
      >
        {#if endpoints.length === 0}
          <div class="px-2.5 py-2 text-[11.5px] text-[#8E929B]">
            Nenhum microfone ativo encontrado.
          </div>
        {:else}
          {#each endpoints as ep (ep.guid)}
            <button
              type="button"
              class={`flex w-full items-center justify-between gap-2 rounded-md px-2.5 py-1.5 text-left text-[12px] transition-colors ${
                activeEndpoint?.guid === ep.guid
                  ? 'bg-white/[0.08] text-[#F5F5F7]'
                  : 'text-[#8E929B] hover:bg-white/[0.05] hover:text-[#F5F5F7]'
              }`}
              onclick={() => {
                deviceMenuOpen = false;
                onSelectDevice(ep.guid);
              }}
            >
              <div class="min-w-0">
                <div class="truncate font-medium">{ep.friendly_name}</div>
                <div class="text-[10.5px] text-[#8E929B] tabular-nums">
                  {Math.round(ep.sample_rate_hz / 1000)} kHz · {ep.channels} ch
                </div>
              </div>
              <span
                class={`shrink-0 rounded px-1.5 py-0.5 text-[10px] font-medium ${
                  ep.apo_installed && !ep.disable_sysfx
                    ? 'bg-[#22C55E]/15 text-[#22C55E]'
                    : 'bg-[#F59E0B]/15 text-[#F59E0B]'
                }`}
              >
                {ep.apo_installed && !ep.disable_sysfx ? '✓ APO' : 'Configurar'}
              </span>
            </button>
          {/each}
        {/if}
      </div>
    {/if}
  </div>
</header>
