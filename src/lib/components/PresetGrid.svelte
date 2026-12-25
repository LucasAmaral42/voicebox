<script lang="ts">
  import { PRESET_LIST, type PresetId, type VoiceBase } from '../types';

  interface Props {
    voiceBase: VoiceBase;
    selectedPreset: PresetId;
    disabled?: boolean;
    onSelectVoiceBase: (voiceBase: VoiceBase) => void;
    onSelectPreset: (preset: PresetId) => void;
  }

  let {
    voiceBase,
    selectedPreset,
    disabled = false,
    onSelectVoiceBase,
    onSelectPreset,
  }: Props = $props();
</script>

<section class="flex flex-col gap-3">
  <!-- Base Vocal -->
  <div class="flex items-center justify-between gap-2">
    <span class="text-[10px] font-medium uppercase tracking-[0.06em] text-[#8E929B]">
      Base vocal
    </span>
    <div
      class="inline-flex rounded-md border border-white/[0.08] bg-[#14161A] p-0.5"
      role="radiogroup"
      aria-label="Base vocal"
    >
      <button
        type="button"
        role="radio"
        aria-checked={voiceBase === 'male'}
        class={`rounded px-2.5 py-1 text-[11px] font-medium transition-colors ${
          voiceBase === 'male'
            ? 'bg-white/[0.11] text-[#F5F5F7]'
            : 'text-[#8E929B] hover:text-[#F5F5F7]'
        }`}
        onclick={() => onSelectVoiceBase('male')}
      >
        Masculina
      </button>
      <button
        type="button"
        role="radio"
        aria-checked={voiceBase === 'female'}
        class={`rounded px-2.5 py-1 text-[11px] font-medium transition-colors ${
          voiceBase === 'female'
            ? 'bg-white/[0.11] text-[#F5F5F7]'
            : 'text-[#8E929B] hover:text-[#F5F5F7]'
        }`}
        onclick={() => onSelectVoiceBase('female')}
      >
        Feminina
      </button>
    </div>
  </div>

  <!-- Grade 2x2 de Presets -->
  <div>
    <div class="mb-2 text-[10px] font-medium uppercase tracking-[0.06em] text-[#8E929B]">
      Preset
    </div>
    <div class="grid grid-cols-2 gap-1.5">
      {#each PRESET_LIST as preset (preset.id)}
        <button
          type="button"
          {disabled}
          class={`group relative flex flex-col items-start rounded-lg border px-3 py-2 text-left transition-all ${
            preset.id === 'blue_voice' ? 'col-span-2' : ''
          } ${
            selectedPreset === preset.id
              ? 'border-[#3B82F6]/45 bg-[#3B82F6]/[0.09] text-[#F5F5F7]'
              : 'border-white/[0.08] bg-[#14161A] text-[#F5F5F7] hover:border-white/[0.14] hover:bg-[#1A1D23]'
          } ${disabled ? 'opacity-55' : ''}`}
          onclick={() => onSelectPreset(preset.id)}
        >
          <div class="flex w-full items-center justify-between gap-1">
            <span class="text-[12.5px] font-medium">{preset.label}</span>
            {#if selectedPreset === preset.id}
              <span class="h-1.5 w-1.5 rounded-full bg-[#3B82F6]"></span>
            {/if}
          </div>
          <span class="mt-0.5 text-[11px] text-[#8E929B]">{preset.subtitle}</span>
        </button>
      {/each}
    </div>
  </div>
</section>
