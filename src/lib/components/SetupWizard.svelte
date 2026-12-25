<script lang="ts">
  import type {
    ApoHealthStatus,
    CaptureEndpointInfo,
    VoiceBase,
  } from '../types';

  interface Props {
    voiceBase: VoiceBase;
    endpoints: CaptureEndpointInfo[];
    activeEndpoint: CaptureEndpointInfo | null;
    health: ApoHealthStatus;
    settingUp: boolean;
    onSelectVoiceBase: (voiceBase: VoiceBase) => void;
    onSelectDevice: (guid: string) => void;
    onOpenDeviceSelector: () => void;
    onRecheck: () => void;
    onRunElevatedSetup: () => void;
    onOpenRecordingSettings: () => void;
    onFinish: () => void;
  }

  let {
    voiceBase,
    endpoints,
    activeEndpoint,
    health,
    settingUp,
    onSelectVoiceBase,
    onSelectDevice,
    onOpenDeviceSelector,
    onRecheck,
    onRunElevatedSetup,
    onOpenRecordingSettings,
    onFinish,
  }: Props = $props();

  const step2Done = $derived(health.apo_installed);
  const step3Done = $derived(
    !!activeEndpoint && activeEndpoint.apo_installed && !activeEndpoint.disable_sysfx,
  );
  const step4Done = $derived(
    health.apo_installed &&
      health.include_configured &&
      health.vst_ready &&
      health.mic_writable,
  );
</script>

<div class="flex flex-col gap-2.5">
  <div class="flex items-center justify-between border-b border-white/[0.08] pb-2.5">
    <div>
      <h1 class="text-[14px] font-semibold tracking-[-0.015em] text-[#F5F5F7]">
        Setup Guiado
      </h1>
      <p class="mt-0.5 text-[11px] text-[#8E929B]">
        Configuração única para usar o microfone real sem cabo virtual.
      </p>
    </div>
    <button
      type="button"
      class="rounded-md px-2 py-1 text-[11px] font-medium text-[#8E929B] transition-colors hover:bg-white/[0.06] hover:text-[#F5F5F7]"
      onclick={onFinish}
    >
      Voltar
    </button>
  </div>

  <!-- Ação principal em 1 clique quando falta Equalizer APO ou VSTs -->
  {#if !step2Done || !step4Done}
    <div class="rounded-lg border border-[#3B82F6]/35 bg-[#3B82F6]/[0.08] p-3">
      <div class="text-[12.5px] font-semibold text-[#F5F5F7]">
        Instalação automática (1 clique)
      </div>
      <p class="mt-0.5 text-[11px] leading-relaxed text-[#C4C7CE]">
        Baixa e instala o Equalizer APO + plugins oficiais (SHA-256) e abre o seletor para você
        marcar seu microfone.
      </p>
      <button
        type="button"
        disabled={settingUp}
        class="mt-2.5 w-full rounded-md bg-[#3B82F6] px-3 py-2 text-[12px] font-medium text-white transition-opacity hover:opacity-90 disabled:opacity-55"
        onclick={onRunElevatedSetup}
      >
        {settingUp
          ? 'Baixando e instalando... (aguarde ~15s)'
          : 'Instalar tudo automaticamente (Admin)'}
      </button>
    </div>
  {/if}

  <!-- Passo 1: Base Vocal -->
  <div class="rounded-lg border border-white/[0.08] bg-[#14161A] p-2.5">
    <div class="flex items-center justify-between gap-2">
      <div class="flex items-center gap-2">
        <span class="flex h-5 w-5 items-center justify-center rounded-full bg-[#3B82F6]/20 text-[10.5px] font-semibold text-[#3B82F6]">1</span>
        <span class="text-[12px] font-medium text-[#F5F5F7]">Base vocal inicial</span>
      </div>
      <div class="inline-flex rounded-md border border-white/[0.08] bg-[#0B0C0E] p-0.5">
        <button
          type="button"
          class={`rounded px-2 py-0.5 text-[11px] font-medium ${
            voiceBase === 'male' ? 'bg-white/[0.12] text-[#F5F5F7]' : 'text-[#8E929B]'
          }`}
          onclick={() => onSelectVoiceBase('male')}
        >
          Masculina
        </button>
        <button
          type="button"
          class={`rounded px-2 py-0.5 text-[11px] font-medium ${
            voiceBase === 'female' ? 'bg-white/[0.12] text-[#F5F5F7]' : 'text-[#8E929B]'
          }`}
          onclick={() => onSelectVoiceBase('female')}
        >
          Feminina
        </button>
      </div>
    </div>
  </div>

  <!-- Passo 2: Equalizer APO -->
  <div class="rounded-lg border border-white/[0.08] bg-[#14161A] p-2.5">
    <div class="flex items-start justify-between gap-2">
      <div class="flex items-start gap-2">
        <span
          class={`flex h-5 w-5 shrink-0 items-center justify-center rounded-full text-[10.5px] font-semibold ${
            step2Done
              ? 'bg-[#22C55E]/20 text-[#22C55E]'
              : 'bg-white/[0.08] text-[#8E929B]'
          }`}
        >
          {step2Done ? '✓' : '2'}
        </span>
        <div>
          <div class="text-[12px] font-medium text-[#F5F5F7]">Equalizer APO</div>
          <p class="mt-0.5 text-[11px] text-[#8E929B]">
            {step2Done
              ? 'Detectado no Windows.'
              : 'Será instalado automaticamente pelo botão azul acima.'}
          </p>
        </div>
      </div>
      {#if !step2Done}
        <button
          type="button"
          class="shrink-0 rounded-md border border-white/[0.12] bg-white/[0.05] px-2.5 py-1 text-[11px] font-medium text-[#F5F5F7] hover:bg-white/[0.1]"
          onclick={onRecheck}
        >
          Verificar
        </button>
      {/if}
    </div>
  </div>

  <!-- Passo 3: Microfone vinculado -->
  <div class="rounded-lg border border-white/[0.08] bg-[#14161A] p-2.5">
    <div class="flex items-start gap-2">
      <span
        class={`flex h-5 w-5 shrink-0 items-center justify-center rounded-full text-[10.5px] font-semibold ${
          step3Done
            ? 'bg-[#22C55E]/20 text-[#22C55E]'
            : 'bg-white/[0.08] text-[#8E929B]'
        }`}
      >
        {step3Done ? '✓' : '3'}
      </span>
      <div class="min-w-0 flex-1">
        <div class="text-[12px] font-medium text-[#F5F5F7]">Microfone vinculado</div>
        {#if endpoints.length > 0}
          <select
            class="mt-1.5 w-full rounded-md border border-white/[0.1] bg-[#0B0C0E] px-2 py-1 text-[11.5px] text-[#F5F5F7] outline-none focus:border-[#3B82F6]/60"
            value={activeEndpoint?.guid ?? ''}
            onchange={(e) => onSelectDevice((e.currentTarget as HTMLSelectElement).value)}
          >
            {#each endpoints as ep (ep.guid)}
              <option value={ep.guid}>
                {ep.friendly_name} ({Math.round(ep.sample_rate_hz / 1000)} kHz · {ep.channels} ch)
              </option>
            {/each}
          </select>
        {/if}
        <div class="mt-2 flex items-center gap-1.5">
          <button
            type="button"
            class="rounded-md border border-white/[0.12] bg-white/[0.05] px-2.5 py-1 text-[11px] font-medium text-[#F5F5F7] hover:bg-white/[0.1]"
            onclick={onOpenDeviceSelector}
          >
            Abrir DeviceSelector
          </button>
          <button
            type="button"
            class="rounded-md px-2 py-1 text-[11px] text-[#8E929B] hover:text-[#F5F5F7]"
            onclick={onRecheck}
          >
            Verificar novamente
          </button>
        </div>
      </div>
    </div>
  </div>

  <!-- Passo 4: Permissão e Plugins VST2 -->
  <div class="rounded-lg border border-white/[0.08] bg-[#14161A] p-2.5">
    <div class="flex items-start justify-between gap-2">
      <div class="flex items-start gap-2">
        <span
          class={`flex h-5 w-5 shrink-0 items-center justify-center rounded-full text-[10.5px] font-semibold ${
            step4Done
              ? 'bg-[#22C55E]/20 text-[#22C55E]'
              : 'bg-white/[0.08] text-[#8E929B]'
          }`}
        >
          {step4Done ? '✓' : '4'}
        </span>
        <div>
          <div class="text-[12px] font-medium text-[#F5F5F7]">Permissão e Plugins VST2</div>
          <p class="mt-0.5 text-[11px] text-[#8E929B]">
            {step4Done
              ? 'Pasta segura, Include e plugins validados por SHA-256.'
              : 'Cria a pasta voicebox, baixa VST2 oficiais (SHA-256) e registra o Include.'}
          </p>
        </div>
      </div>
    </div>
    <button
      type="button"
      disabled={settingUp}
      class={`mt-2.5 w-full rounded-md px-3 py-1.5 text-[11.5px] font-medium transition-opacity hover:opacity-90 disabled:opacity-50 ${
        step4Done
          ? 'border border-white/[0.12] bg-white/[0.05] text-[#F5F5F7] hover:bg-white/[0.1]'
          : 'bg-[#3B82F6] text-white'
      }`}
      onclick={onRunElevatedSetup}
    >
      {#if settingUp}
        Configurando...
      {:else if step4Done}
        Reaplicar configuração (Admin)
      {:else}
        Configurar automaticamente (Admin)
      {/if}
    </button>
  </div>

  <!-- Passo 5: Conferência Final & Dica Discord / Windows -->
  <div class="rounded-lg border border-white/[0.08] bg-[#14161A] p-2.5">
    <div class="flex items-start gap-2">
      <span class="flex h-5 w-5 shrink-0 items-center justify-center rounded-full bg-white/[0.08] text-[10.5px] font-semibold text-[#8E929B]">5</span>
      <div class="text-[11px] leading-relaxed text-[#8E929B]">
        <div class="mb-1 text-[12px] font-medium text-[#F5F5F7]">
          Dica rápida (Discord e Windows)
        </div>
        <ul class="list-disc space-y-0.5 pl-4">
          <li>
            No <span class="text-[#F5F5F7]">Discord</span>: desligue
            <span class="text-[#F5F5F7]">Krisp / Supressão de ruído</span> e
            <span class="text-[#F5F5F7]">AGC</span> para evitar dupla filtragem.
          </li>
          <li>
            No <span class="text-[#F5F5F7]">Windows</span>: deixe
            <span class="text-[#F5F5F7]">48 kHz</span>,
            <span class="text-[#F5F5F7]">Modo Exclusivo OFF</span> e volume ~85–90%.
          </li>
        </ul>
        <button
          type="button"
          class="mt-2 rounded-md border border-white/[0.1] bg-[#0B0C0E] px-2 py-1 text-[10.5px] font-medium text-[#F5F5F7] hover:bg-white/[0.06]"
          onclick={onOpenRecordingSettings}
        >
          Abrir propriedades de gravação
        </button>
      </div>
    </div>
  </div>

  <button
    type="button"
    class="w-full rounded-lg border border-white/[0.12] bg-[#14161A] py-2 text-[12px] font-medium text-[#F5F5F7] transition-colors hover:bg-[#1A1D23]"
    onclick={onFinish}
  >
    Concluir e abrir controles
  </button>
</div>
