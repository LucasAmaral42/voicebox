<script lang="ts">
  import type { VoiceTestState } from '../types';

  interface Props {
    testState: VoiceTestState;
    disabled?: boolean;
    onStartRecord: () => void;
    onStop: () => void;
  }

  let { testState, disabled = false, onStartRecord, onStop }: Props = $props();

  const remaining = $derived(
    Math.max(0, Math.ceil(testState.max_seconds - testState.seconds_elapsed)),
  );
</script>

<section class="flex flex-col gap-2">
  {#if testState.phase === 'idle'}
    <button
      type="button"
      {disabled}
      class={`flex w-full items-center justify-center gap-2 rounded-lg border border-white/[0.12] bg-[#14161A] px-3.5 py-2.5 text-[12.5px] font-medium text-[#F5F5F7] transition-all hover:border-white/[0.2] hover:bg-[#1A1D23] ${
        disabled ? 'cursor-not-allowed opacity-45' : ''
      }`}
      onclick={onStartRecord}
    >
      <svg
        class="h-3.5 w-3.5 text-[#8E929B]"
        viewBox="0 0 24 24"
        fill="none"
        stroke="currentColor"
        stroke-width="1.8"
        stroke-linecap="round"
        stroke-linejoin="round"
      >
        <path d="M12 2a3 3 0 0 0-3 3v7a3 3 0 0 0 6 0V5a3 3 0 0 0-3-3Z" />
        <path d="M19 10v2a7 7 0 0 1-14 0v-2" />
        <line x1="12" x2="12" y1="19" y2="22" />
      </svg>
      <span>Testar minha voz (gravar {testState.max_seconds}s e ouvir)</span>
    </button>
  {:else if testState.phase === 'recording'}
    <div
      class="flex items-center justify-between gap-2 rounded-lg border border-[#EF4444]/40 bg-[#EF4444]/10 px-3.5 py-2.5"
    >
      <div class="flex items-center gap-2 text-[12.5px] font-medium text-[#FCA5A5]">
        <span class="h-2 w-2 rounded-full bg-[#EF4444] animate-pulse"></span>
        <span class="tabular-nums">Gravando... ({remaining}s)</span>
      </div>
      <button
        type="button"
        class="rounded-md border border-[#EF4444]/35 bg-black/25 px-2.5 py-1 text-[11px] font-medium text-[#F5F5F7] transition-colors hover:bg-black/40"
        onclick={onStop}
      >
        Parar
      </button>
    </div>
  {:else}
    <div class="flex flex-col gap-1.5">
      <div
        class="flex items-center justify-between gap-2 rounded-lg border border-[#3B82F6]/35 bg-[#3B82F6]/10 px-3.5 py-2.5"
      >
        <div class="flex items-center gap-2 text-[12px] font-medium text-[#F5F5F7]">
          <span class="h-2 w-2 rounded-full bg-[#3B82F6] animate-pulse"></span>
          <span>Reproduzindo em loop</span>
        </div>
        <div class="flex items-center gap-1.5">
          <button
            type="button"
            class="rounded-md border border-white/[0.12] bg-black/25 px-2.5 py-1 text-[11px] font-medium text-[#F5F5F7] transition-colors hover:bg-black/45"
            onclick={onStartRecord}
          >
            Regravar
          </button>
          <button
            type="button"
            class="rounded-md border border-white/[0.12] bg-black/25 px-2.5 py-1 text-[11px] font-medium text-[#8E929B] transition-colors hover:bg-black/45 hover:text-[#F5F5F7]"
            onclick={onStop}
          >
            Parar teste
          </button>
        </div>
      </div>

      {#if testState.stale}
        <div
          class="flex items-center justify-center rounded-md border border-[#F59E0B]/25 bg-[#F59E0B]/[0.08] px-2.5 py-1 text-[11px] text-[#FCD34D]"
        >
          Regrave para ouvir a alteração
        </div>
      {/if}
    </div>
  {/if}
</section>
