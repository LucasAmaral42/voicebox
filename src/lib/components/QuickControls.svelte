<script lang="ts">
  import {
    PRESET_LIST,
    type NoiseReduction,
    type PresetId,
    type PresetOverrides,
  } from '../types';

  interface Props {
    preset: PresetId;
    overrides: PresetOverrides;
    sampleRateHz: number | null;
    onChangeOverrides: (next: PresetOverrides) => void;
    onReset: () => void;
  }

  let {
    preset,
    overrides,
    sampleRateHz,
    onChangeOverrides,
    onReset,
  }: Props = $props();

  const rnnoiseAvailable = $derived(sampleRateHz === null || sampleRateHz === 48000);

  const defaultNr = $derived(
    PRESET_LIST.find((p) => p.id === preset)?.defaultNoiseReduction ?? 'light',
  );

  const activeNr = $derived<NoiseReduction>(overrides.noise_reduction ?? defaultNr);

  const hasChanges = $derived(
    overrides.noise_reduction !== null ||
      overrides.warmth !== 0 ||
      overrides.clarity !== 0,
  );

  function formatSigned(val: number): string {
    if (val > 0) return `+${val}`;
    return `${val}`;
  }

  const nrOptions: { id: NoiseReduction; label: string }[] = [
    { id: 'off', label: 'Off' },
    { id: 'light', label: 'Leve' },
    { id: 'strong', label: 'Forte' },
  ];

  function setNoiseReduction(level: NoiseReduction) {
    if (level === 'strong' && !rnnoiseAvailable) return;
    onChangeOverrides({
      ...overrides,
      noise_reduction: level === defaultNr ? null : level,
    });
  }

  function setWarmth(val: number) {
    onChangeOverrides({ ...overrides, warmth: val });
  }

  function setClarity(val: number) {
    onChangeOverrides({ ...overrides, clarity: val });
  }
</script>

<section class="rounded-lg border border-white/[0.08] bg-[#14161A] px-3.5 py-2.5">
  <div class="mb-2.5 flex items-center justify-between gap-2">
    <span class="text-[10px] font-medium uppercase tracking-[0.06em] text-[#8E929B]">
      Ajuste rápido <span class="text-white/30">· salvo no preset</span>
    </span>
    <button
      type="button"
      disabled={!hasChanges}
      class={`text-[11px] font-medium transition-colors ${
        hasChanges
          ? 'text-[#8E929B] hover:text-[#F5F5F7]'
          : 'cursor-default text-white/20'
      }`}
      onclick={onReset}
    >
      Restaurar
    </button>
  </div>

  <div class="flex flex-col gap-3">
    <!-- Redução de Ruído -->
    <div class="flex items-center justify-between gap-3">
      <span class="text-[12px] text-[#F5F5F7]">Redução de ruído</span>
      <div
        class="inline-flex rounded-md border border-white/[0.08] bg-[#0B0C0E] p-0.5"
        role="radiogroup"
        aria-label="Redução de ruído"
      >
        {#each nrOptions as opt (opt.id)}
          <button
            type="button"
            role="radio"
            aria-checked={activeNr === opt.id}
            disabled={opt.id === 'strong' && !rnnoiseAvailable}
            title={opt.id === 'strong' && !rnnoiseAvailable
              ? 'RNNoise requer microfone em 48 kHz'
              : undefined}
            class={`rounded px-2.5 py-1 text-[11px] font-medium transition-colors ${
              activeNr === opt.id
                ? 'bg-white/[0.12] text-[#F5F5F7]'
                : opt.id === 'strong' && !rnnoiseAvailable
                  ? 'cursor-not-allowed text-white/20'
                  : 'text-[#8E929B] hover:text-[#F5F5F7]'
            }`}
            onclick={() => setNoiseReduction(opt.id)}
          >
            {opt.label}
          </button>
        {/each}
      </div>
    </div>

    <!-- Graves / Corpo -->
    <div class="flex flex-col gap-1">
      <div class="flex items-center justify-between text-[12px]">
        <label for="slider-warmth" class="text-[#F5F5F7]">Graves / Corpo</label>
        <span class="text-[11px] text-[#8E929B] tabular-nums">
          {formatSigned(overrides.warmth)}
        </span>
      </div>
      <input
        id="slider-warmth"
        type="range"
        min="-3"
        max="3"
        step="1"
        class="vb-slider"
        value={overrides.warmth}
        oninput={(e) => setWarmth(Number((e.currentTarget as HTMLInputElement).value))}
      />
    </div>

    <!-- Clareza -->
    <div class="flex flex-col gap-1">
      <div class="flex items-center justify-between text-[12px]">
        <label for="slider-clarity" class="text-[#F5F5F7]">Clareza</label>
        <span class="text-[11px] text-[#8E929B] tabular-nums">
          {formatSigned(overrides.clarity)}
        </span>
      </div>
      <input
        id="slider-clarity"
        type="range"
        min="-3"
        max="3"
        step="1"
        class="vb-slider"
        value={overrides.clarity}
        oninput={(e) => setClarity(Number((e.currentTarget as HTMLInputElement).value))}
      />
    </div>
  </div>
</section>
