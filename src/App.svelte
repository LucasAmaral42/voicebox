<script lang="ts">
  import { listen } from '@tauri-apps/api/event';
  import {
    checkUpdates,
    copyDiagnostics,
    getAppState,
    getVuLevel,
    installUpdate,
    isTauriRuntime,
    openDeviceSelector,
    openRecordingSettings,
    resetCurrentPreset,
    runElevatedSetup,
    selectDevice,
    setAutostart,
    setEnabled,
    setPreset,
    setPresetOverrides,
    setVoiceBase,
    startVoiceTestRecord,
    stopVoiceTest,
  } from './lib/api';
  import HeaderBar from './lib/components/HeaderBar.svelte';
  import PresetGrid from './lib/components/PresetGrid.svelte';
  import QuickControls from './lib/components/QuickControls.svelte';
  import SetupWizard from './lib/components/SetupWizard.svelte';
  import StatusBanner from './lib/components/StatusBanner.svelte';
  import VoiceTestBar from './lib/components/VoiceTestBar.svelte';
  import VuMeter from './lib/components/VuMeter.svelte';
  import {
    DEFAULT_OVERRIDES,
    type AppSnapshot,
    type PresetId,
    type PresetOverrides,
    type VoiceBase,
    type VoiceTestState,
    type VuLevel,
  } from './lib/types';

  const MAX_RECORD_SECONDS = 6;

  let snapshot = $state<AppSnapshot | null>(null);
  let showSetup = $state(false);
  let setupAutoChecked = false;
  let settingUp = $state(false);
  let toast = $state<string | null>(null);
  let toastTimer: ReturnType<typeof setTimeout> | null = null;
  let overrideTimer: ReturnType<typeof setTimeout> | null = null;
  let testTimer: ReturnType<typeof setInterval> | null = null;

  let vuLevel = $state<VuLevel>({ rms_db: -60, peak_db: -60, clipping: false });
  let testState = $state<VoiceTestState>({
    phase: 'idle',
    seconds_elapsed: 0,
    max_seconds: MAX_RECORD_SECONDS,
    stale: false,
  });

  const activeProfile = $derived.by(() => {
    if (!snapshot) return null;
    return (
      snapshot.state.profiles.find(
        (p) => p.id === snapshot!.state.active_profile_id,
      ) ??
      snapshot.state.profiles[0] ??
      null
    );
  });

  const activeEndpoint = $derived.by(() => {
    if (!snapshot) return null;
    const targetGuid = snapshot.state.device?.guid;
    return (
      snapshot.endpoints.find((e) => e.guid === targetGuid) ??
      snapshot.endpoints[0] ??
      null
    );
  });

  const currentOverrides = $derived<PresetOverrides>(
    activeProfile
      ? (activeProfile.preset_overrides[activeProfile.preset] ?? DEFAULT_OVERRIDES)
      : DEFAULT_OVERRIDES,
  );

  function clearOverrideTimer() {
    if (overrideTimer) {
      clearTimeout(overrideTimer);
      overrideTimer = null;
    }
  }

  function showToast(message: string) {
    toast = message;
    if (toastTimer) clearTimeout(toastTimer);
    toastTimer = setTimeout(() => {
      toast = null;
    }, 2400);
  }

  function markTestStaleIfPlaying() {
    if (testState.phase === 'playing' && !testState.stale) {
      testState = { ...testState, stale: true };
    }
  }

  async function refreshState() {
    const next = await getAppState();
    snapshot = next;
    if (!setupAutoChecked) {
      setupAutoChecked = true;
      const needsInitialSetup =
        !next.health.apo_installed ||
        !next.health.include_configured ||
        !next.health.mic_writable ||
        !next.health.vst_ready;
      if (needsInitialSetup) {
        showSetup = true;
      }
    }
  }

  $effect(() => {
    void refreshState();
    let unlisten: (() => void) | null = null;
    let disposed = false;

    if (isTauriRuntime()) {
      void listen('state-changed', () => {
        void refreshState();
      }).then((fn) => {
        if (disposed) {
          fn();
        } else {
          unlisten = fn;
        }
      });
    }

    return () => {
      disposed = true;
      if (unlisten) unlisten();
      if (toastTimer) {
        clearTimeout(toastTimer);
        toastTimer = null;
      }
      clearOverrideTimer();
      if (testTimer) {
        clearInterval(testTimer);
        testTimer = null;
      }
    };
  });

  // Polling leve do VU meter enquanto a tela principal estiver visível.
  $effect(() => {
    if (showSetup || !snapshot) return;
    let alive = true;
    const interval = setInterval(async () => {
      const next = await getVuLevel();
      if (alive) vuLevel = next;
    }, 80);

    return () => {
      alive = false;
      clearInterval(interval);
    };
  });

  async function handleToggleEnabled() {
    if (!snapshot) return;
    markTestStaleIfPlaying();
    snapshot = await setEnabled(!snapshot.state.enabled);
  }

  async function handleSelectVoiceBase(voiceBase: VoiceBase) {
    markTestStaleIfPlaying();
    snapshot = await setVoiceBase(voiceBase);
  }

  async function handleSelectPreset(preset: PresetId) {
    clearOverrideTimer();
    markTestStaleIfPlaying();
    snapshot = await setPreset(preset);
  }

  function handleChangeOverrides(next: PresetOverrides) {
    if (!snapshot || !activeProfile) return;
    markTestStaleIfPlaying();

    // Atualização otimista imediata na UI + debounce de 200 ms para não recriar VSTs em excesso.
    activeProfile.preset_overrides[activeProfile.preset] = { ...next };

    clearOverrideTimer();
    overrideTimer = setTimeout(async () => {
      overrideTimer = null;
      snapshot = await setPresetOverrides(next);
    }, 200);
  }

  async function handleResetPreset() {
    clearOverrideTimer();
    markTestStaleIfPlaying();
    snapshot = await resetCurrentPreset();
    showToast('Preset restaurado para o padrão');
  }

  async function handleSelectDevice(guid: string) {
    markTestStaleIfPlaying();
    snapshot = await selectDevice(guid);
  }

  async function handleToggleAutostart() {
    if (!snapshot) return;
    const next = await setAutostart(!snapshot.autostart_enabled);
    snapshot = { ...snapshot, autostart_enabled: next };
    showToast(
      next
        ? 'VoiceBox iniciará minimizado com o Windows'
        : 'Início automático desativado',
    );
  }

  async function handleCopyDiagnostics() {
    await copyDiagnostics();
    showToast('Diagnóstico copiado');
  }

  async function handleCheckUpdates() {
    if (!snapshot) return;
    try {
      const update = await checkUpdates();
      snapshot = { ...snapshot, update };
      showToast(
        update?.available
          ? `Versão v${update.version} disponível`
          : 'Você já está na versão mais recente',
      );
    } catch (err) {
      showToast(err instanceof Error ? err.message : String(err));
    }
  }

  async function handleInstallUpdate() {
    showToast('Baixando e instalando atualização...');
    try {
      await installUpdate();
    } catch (err) {
      showToast(err instanceof Error ? err.message : String(err));
    }
  }

  async function handleRunElevatedSetup() {
    settingUp = true;
    try {
      const next = await runElevatedSetup();
      snapshot = next;
      const active =
        next.endpoints.find((e) => e.guid === next.state.device?.guid) ??
        next.endpoints[0] ??
        null;
      if (active && !active.apo_installed) {
        showToast('Instalado! Marque seu microfone no DeviceSelector e clique em Verificar.');
      } else {
        showToast('Tudo configurado com sucesso!');
      }
    } catch (err) {
      showToast(err instanceof Error ? err.message : String(err));
    } finally {
      settingUp = false;
    }
  }

  async function handleRecheckSetup() {
    await refreshState();
    if (!snapshot) return;
    if (!snapshot.health.apo_installed) {
      showToast('Equalizer APO não encontrado — clique em Instalar tudo automaticamente.');
      return;
    }
    const active =
      snapshot.endpoints.find((e) => e.guid === snapshot!.state.device?.guid) ??
      snapshot.endpoints[0] ??
      null;
    if (active && !active.apo_installed) {
      showToast('APO instalado! Agora marque seu microfone no DeviceSelector.');
      return;
    }
    showToast('Tudo verificado e pronto!');
  }

  async function handleStartRecord() {
    if (testTimer) clearInterval(testTimer);
    await startVoiceTestRecord();
    testState = {
      phase: 'recording',
      seconds_elapsed: 0,
      max_seconds: MAX_RECORD_SECONDS,
      stale: false,
    };

    const startedAt = Date.now();
    testTimer = setInterval(() => {
      const elapsed = (Date.now() - startedAt) / 1000;
      if (elapsed >= MAX_RECORD_SECONDS) {
        if (testTimer) clearInterval(testTimer);
        testTimer = null;
        testState = {
          phase: 'playing',
          seconds_elapsed: MAX_RECORD_SECONDS,
          max_seconds: MAX_RECORD_SECONDS,
          stale: false,
        };
      } else {
        testState = { ...testState, seconds_elapsed: elapsed };
      }
    }, 100);
  }

  async function handleStopTest() {
    if (testTimer) {
      clearInterval(testTimer);
      testTimer = null;
    }
    const wasRecording = testState.phase === 'recording';
    await stopVoiceTest();

    if (wasRecording && testState.seconds_elapsed >= 0.4) {
      testState = { ...testState, phase: 'playing', stale: false };
    } else {
      testState = {
        phase: 'idle',
        seconds_elapsed: 0,
        max_seconds: MAX_RECORD_SECONDS,
        stale: false,
      };
    }
  }
</script>

<main class="flex min-h-screen w-full items-start justify-center bg-[#0B0C0E] p-3.5">
  <div class="w-full max-w-[392px] flex flex-col gap-3">
    {#if !snapshot || !activeProfile}
      <div class="flex h-64 items-center justify-center text-[12px] text-[#8E929B]">
        Carregando VoiceBox...
      </div>
    {:else if showSetup}
      <SetupWizard
        voiceBase={activeProfile.voice_base}
        endpoints={snapshot.endpoints}
        {activeEndpoint}
        health={snapshot.health}
        {settingUp}
        onSelectVoiceBase={handleSelectVoiceBase}
        onSelectDevice={handleSelectDevice}
        onOpenDeviceSelector={() => void openDeviceSelector()}
        onRecheck={() => void handleRecheckSetup()}
        onRunElevatedSetup={handleRunElevatedSetup}
        onOpenRecordingSettings={() => void openRecordingSettings()}
        onFinish={() => (showSetup = false)}
      />
    {:else}
      <HeaderBar
        enabled={snapshot.state.enabled}
        {activeEndpoint}
        endpoints={snapshot.endpoints}
        autostartEnabled={snapshot.autostart_enabled}
        onToggleEnabled={handleToggleEnabled}
        onSelectDevice={handleSelectDevice}
        onToggleAutostart={handleToggleAutostart}
        onOpenSetup={() => (showSetup = true)}
        onCopyDiagnostics={handleCopyDiagnostics}
        onCheckUpdates={handleCheckUpdates}
      />

      <StatusBanner
        health={snapshot.health}
        {activeEndpoint}
        update={snapshot.update}
        onRepair={() => (showSetup = true)}
        onOpenRecordingSettings={() => void openRecordingSettings()}
        onInstallUpdate={handleInstallUpdate}
      />

      <VuMeter
        level={vuLevel}
        {activeEndpoint}
        enabled={snapshot.state.enabled}
      />

      <PresetGrid
        voiceBase={activeProfile.voice_base}
        selectedPreset={activeProfile.preset}
        disabled={!snapshot.state.enabled}
        onSelectVoiceBase={handleSelectVoiceBase}
        onSelectPreset={handleSelectPreset}
      />

      <div class={!snapshot.state.enabled ? 'opacity-65 transition-opacity' : 'transition-opacity'}>
        <QuickControls
          preset={activeProfile.preset}
          overrides={currentOverrides}
          sampleRateHz={activeEndpoint?.sample_rate_hz ?? null}
          onChangeOverrides={handleChangeOverrides}
          onReset={handleResetPreset}
        />
      </div>

      <VoiceTestBar
        {testState}
        disabled={!activeEndpoint || !activeEndpoint.is_active}
        onStartRecord={handleStartRecord}
        onStop={handleStopTest}
      />
    {/if}
  </div>

  {#if toast}
    <div
      class="fixed bottom-3 left-1/2 z-50 -translate-x-1/2 rounded-full border border-white/[0.12] bg-[#14161A]/95 px-3 py-1.5 text-[11.5px] font-medium text-[#F5F5F7] shadow-xl backdrop-blur"
    >
      {toast}
    </div>
  {/if}
</main>
