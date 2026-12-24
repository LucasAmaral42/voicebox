<script lang="ts">
  import type { CaptureEndpointInfo, VuLevel } from '../types';

  interface Props {
    level: VuLevel;
    activeEndpoint: CaptureEndpointInfo | null;
    enabled: boolean;
  }

  let { level, activeEndpoint, enabled }: Props = $props();

  function dbToPercent(db: number): number {
    const clamped = Math.max(-60, Math.min(0, db));
    return ((clamped + 60) / 60) * 100;
  }

  const disconnected = $derived(!activeEndpoint || !activeEndpoint.is_active);
  const muted = $derived(!!activeEndpoint && activeEndpoint.is_active && activeEndpoint.is_muted);
  const rmsPct = $derived(disconnected || muted ? 0 : dbToPercent(level.rms_db));
  const peakPct = $derived(disconnected || muted ? 0 : dbToPercent(level.peak_db));
  const dbText = $derived(
    disconnected || muted || level.rms_db <= -59.5
      ? '-∞ dB'
      : `${Math.round(level.rms_db)} dB`,
  );
  const barColor = $derived(
    level.clipping
      ? 'bg-[#EF4444]'
      : enabled
        ? 'bg-gradient-to-r from-[#22C55E] via-[#22C55E] to-[#3B82F6]'
        : 'bg-[#8E929B]/70',
  );
</script>

<section class="rounded-lg border border-white/[0.08] bg-[#14161A] px-3.5 py-2.5">
  <div class="mb-2 flex items-center justify-between gap-2">
    <span class="text-[10px] font-medium uppercase tracking-[0.06em] text-[#8E929B]">
      Nível do microfone {enabled ? '(pós-efeito)' : '(original)'}
    </span>
    {#if muted}
      <span
        class="rounded bg-[#F59E0B]/15 px-1.5 py-0.5 text-[10px] font-medium text-[#F59E0B]"
      >
        Microfone mutado
      </span>
    {:else if !disconnected}
      <span
        class={`text-[11px] font-medium tabular-nums ${
          level.clipping ? 'text-[#EF4444]' : 'text-[#F5F5F7]'
        }`}
      >
        {dbText}
      </span>
    {/if}
  </div>

  {#if disconnected}
    <div
      class="flex h-2.5 items-center text-[11px] text-[#8E929B]"
    >
      Microfone desconectado — aguardando reconexão...
    </div>
  {:else}
    <div class="relative h-2 w-full overflow-hidden rounded-full bg-white/[0.07]">
      <div
        class={`h-full rounded-full transition-[width] duration-75 ease-out ${barColor}`}
        style={`width: ${rmsPct.toFixed(1)}%`}
      ></div>
      {#if peakPct > 1}
        <div
          class={`absolute top-0 h-full w-0.5 transition-[left] duration-100 ${
            level.clipping ? 'bg-[#EF4444]' : 'bg-white/75'
          }`}
          style={`left: calc(${peakPct.toFixed(1)}% - 2px)`}
        ></div>
      {/if}
    </div>
  {/if}
</section>
