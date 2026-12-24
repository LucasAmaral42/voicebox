<script lang="ts">
  import type { ApoHealthStatus, CaptureEndpointInfo, UpdateInfo } from '../types';

  interface Props {
    health: ApoHealthStatus;
    activeEndpoint: CaptureEndpointInfo | null;
    update: UpdateInfo | null;
    onRepair: () => void;
    onOpenRecordingSettings: () => void;
    onInstallUpdate: () => void;
  }

  let {
    health,
    activeEndpoint,
    update,
    onRepair,
    onOpenRecordingSettings,
    onInstallUpdate,
  }: Props = $props();

  const non48k = $derived(
    activeEndpoint !== null &&
      activeEndpoint.is_active &&
      activeEndpoint.sample_rate_hz !== 48000,
  );
</script>

{#if update?.available}
  <div
    class="flex items-center justify-between gap-2 rounded-lg border border-[#3B82F6]/30 bg-[#3B82F6]/10 px-3 py-2 text-[11.5px]"
  >
    <span class="text-[#F5F5F7]">
      Nova versão <span class="font-medium tabular-nums">v{update.version}</span> disponível
    </span>
    <button
      type="button"
      class="shrink-0 rounded-md bg-[#3B82F6] px-2.5 py-1 text-[11px] font-medium text-white transition-opacity hover:opacity-90"
      onclick={onInstallUpdate}
    >
      Atualizar
    </button>
  </div>
{/if}

{#if health.issue !== 'none'}
  <div
    class={`flex items-center justify-between gap-2 rounded-lg border px-3 py-2 text-[11.5px] ${
      health.issue === 'apo_missing' || health.issue === 'acl_error'
        ? 'border-[#EF4444]/30 bg-[#EF4444]/10 text-[#FCA5A5]'
        : 'border-[#F59E0B]/30 bg-[#F59E0B]/10 text-[#FCD34D]'
    }`}
  >
    <span class="leading-snug">
      {health.message ??
        (health.issue === 'usb_port_changed'
          ? 'Microfone em nova porta USB — re-vincule no Equalizer APO.'
          : 'Integração com Equalizer APO precisa de atenção.')}
    </span>
    <button
      type="button"
      class="shrink-0 rounded-md border border-current/30 bg-black/20 px-2.5 py-1 text-[11px] font-medium transition-colors hover:bg-black/35"
      onclick={onRepair}
    >
      Reparar
    </button>
  </div>
{:else if non48k}
  <div
    class="flex items-center justify-between gap-2 rounded-lg border border-[#F59E0B]/30 bg-[#F59E0B]/10 px-3 py-2 text-[11.5px] text-[#FCD34D]"
  >
    <span class="leading-snug">
      Microfone em {Math.round((activeEndpoint?.sample_rate_hz ?? 0) / 1000)} kHz.
      RNNoise exige 48 kHz (opção Forte bloqueada).
    </span>
    <button
      type="button"
      class="shrink-0 rounded-md border border-[#F59E0B]/30 bg-black/20 px-2 py-1 text-[11px] font-medium transition-colors hover:bg-black/35"
      onclick={onOpenRecordingSettings}
    >
      Abrir som
    </button>
  </div>
{/if}
