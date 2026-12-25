import { invoke } from '@tauri-apps/api/core';
import type {
  AppSnapshot,
  CaptureEndpointInfo,
  PresetId,
  PresetOverrides,
  UpdateInfo,
  VoiceBase,
  VuLevel,
} from './types';

export function isTauriRuntime(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

// === Mock em memória para preview/validação no navegador (Vite) ===

function createMockSnapshot(): AppSnapshot {
  const endpoints: CaptureEndpointInfo[] = [
    {
      guid: '{00000000-0000-0000-0000-000000000001}',
      friendly_name: 'Microfone (Headset Demo)',
      hardware_id: 'USB\\VID_0000&PID_0001',
      sample_rate_hz: 48000,
      channels: 1,
      is_active: true,
      is_muted: false,
      apo_installed: true,
      disable_sysfx: false,
    },
    {
      guid: '{00000000-0000-0000-0000-000000000002}',
      friendly_name: 'Microfone USB Secundário (Demo)',
      hardware_id: 'USB\\VID_0000&PID_0002',
      sample_rate_hz: 48000,
      channels: 2,
      is_active: true,
      is_muted: false,
      apo_installed: false,
      disable_sysfx: false,
    },
  ];

  return {
    state: {
      schema_version: 1,
      enabled: true,
      device: {
        guid: endpoints[0].guid,
        friendly_name: endpoints[0].friendly_name,
        hardware_id: endpoints[0].hardware_id,
      },
      active_profile_id: 'default',
      profiles: [
        {
          id: 'default',
          name: 'Padrão',
          voice_base: 'male',
          preset: 'broadcast',
          preset_overrides: {
            blue_voice: { noise_reduction: null, warmth: 0, clarity: 0 },
            clean: { noise_reduction: null, warmth: 0, clarity: 0 },
            broadcast: { noise_reduction: null, warmth: 0, clarity: 0 },
            clarity: { noise_reduction: null, warmth: 0, clarity: 0 },
            night: { noise_reduction: null, warmth: 0, clarity: 0 },
          },
        },
      ],
    },
    endpoints,
    health: {
      apo_installed: true,
      include_configured: true,
      vst_ready: true,
      mic_writable: true,
      issue: 'none',
      message: null,
    },
    autostart_enabled: true,
    app_version: '0.1.0',
    update: null,
  };
}

let mockDb: AppSnapshot = createMockSnapshot();
let mockTick = 0;

function cloneSnapshot(): AppSnapshot {
  return structuredClone(mockDb);
}

function activeMockProfile() {
  return (
    mockDb.state.profiles.find((p) => p.id === mockDb.state.active_profile_id) ??
    mockDb.state.profiles[0]
  );
}

// === API unificada ===

export async function getAppState(): Promise<AppSnapshot> {
  if (isTauriRuntime()) {
    return invoke<AppSnapshot>('get_app_state');
  }
  return cloneSnapshot();
}

export async function setEnabled(enabled: boolean): Promise<AppSnapshot> {
  if (isTauriRuntime()) {
    return invoke<AppSnapshot>('set_enabled', { enabled });
  }
  mockDb.state.enabled = enabled;
  return cloneSnapshot();
}

export async function setVoiceBase(voiceBase: VoiceBase): Promise<AppSnapshot> {
  if (isTauriRuntime()) {
    return invoke<AppSnapshot>('set_voice_base', { voiceBase });
  }
  activeMockProfile().voice_base = voiceBase;
  return cloneSnapshot();
}

export async function setPreset(preset: PresetId): Promise<AppSnapshot> {
  if (isTauriRuntime()) {
    return invoke<AppSnapshot>('set_preset', { preset });
  }
  activeMockProfile().preset = preset;
  return cloneSnapshot();
}

export async function setPresetOverrides(
  overrides: PresetOverrides,
): Promise<AppSnapshot> {
  if (isTauriRuntime()) {
    return invoke<AppSnapshot>('set_preset_overrides', { overrides });
  }
  const profile = activeMockProfile();
  profile.preset_overrides[profile.preset] = {
    noise_reduction: overrides.noise_reduction,
    warmth: Math.max(-3, Math.min(3, overrides.warmth)),
    clarity: Math.max(-3, Math.min(3, overrides.clarity)),
  };
  return cloneSnapshot();
}

export async function resetCurrentPreset(): Promise<AppSnapshot> {
  if (isTauriRuntime()) {
    return invoke<AppSnapshot>('reset_current_preset');
  }
  const profile = activeMockProfile();
  profile.preset_overrides[profile.preset] = {
    noise_reduction: null,
    warmth: 0,
    clarity: 0,
  };
  return cloneSnapshot();
}

export async function selectDevice(guid: string): Promise<AppSnapshot> {
  if (isTauriRuntime()) {
    return invoke<AppSnapshot>('select_device', { guid });
  }
  const found = mockDb.endpoints.find((e) => e.guid === guid);
  if (found) {
    mockDb.state.device = {
      guid: found.guid,
      friendly_name: found.friendly_name,
      hardware_id: found.hardware_id,
    };
    mockDb.health.issue = found.apo_installed ? 'none' : 'device_unlinked';
    mockDb.health.message = found.apo_installed
      ? null
      : 'Microfone ainda não está vinculado ao Equalizer APO.';
  }
  return cloneSnapshot();
}

export async function startVoiceTestRecord(): Promise<void> {
  if (isTauriRuntime()) {
    await invoke('start_voice_test_record');
  }
}

export async function stopVoiceTest(): Promise<void> {
  if (isTauriRuntime()) {
    await invoke('stop_voice_test');
  }
}

export async function getVuLevel(): Promise<VuLevel> {
  if (isTauriRuntime()) {
    return invoke<VuLevel>('get_vu_level');
  }
  mockTick += 0.28;
  const active = mockDb.endpoints.find(
    (e) => e.guid === mockDb.state.device?.guid,
  );
  if (!active || !active.is_active || active.is_muted) {
    return { rms_db: -60, peak_db: -60, clipping: false };
  }
  const base = mockDb.state.enabled ? -22 : -29;
  const wave = Math.sin(mockTick) * 9 + Math.sin(mockTick * 2.7) * 5;
  const rms = Math.max(-56, Math.min(-4, base + wave));
  const peak = Math.min(-0.5, rms + 5.5);
  return {
    rms_db: rms,
    peak_db: peak,
    clipping: peak >= -1.0,
  };
}

export async function setAutostart(enabled: boolean): Promise<boolean> {
  if (isTauriRuntime()) {
    return invoke<boolean>('set_autostart', { enabled });
  }
  mockDb.autostart_enabled = enabled;
  return enabled;
}

export async function copyDiagnostics(): Promise<string> {
  if (isTauriRuntime()) {
    return invoke<string>('copy_diagnostics');
  }
  const active = mockDb.endpoints.find(
    (e) => e.guid === mockDb.state.device?.guid,
  );
  const report = [
    `VoiceBox v${mockDb.app_version}`,
    `Dispositivo: ${active?.friendly_name ?? 'Nenhum'} (${active?.sample_rate_hz ?? 0} Hz, ${active?.channels ?? 0} ch)`,
    `APO instalado: ${mockDb.health.apo_installed ? 'sim' : 'não'} | Status: ${mockDb.health.issue}`,
  ].join('\n');
  if (navigator.clipboard?.writeText) {
    await navigator.clipboard.writeText(report).catch(() => {});
  }
  return report;
}

export async function checkUpdates(): Promise<UpdateInfo | null> {
  if (isTauriRuntime()) {
    return invoke<UpdateInfo | null>('check_updates');
  }
  return null;
}

export async function installUpdate(): Promise<void> {
  if (isTauriRuntime()) {
    await invoke('install_update');
  }
}

export async function runElevatedSetup(): Promise<AppSnapshot> {
  if (isTauriRuntime()) {
    return invoke<AppSnapshot>('run_elevated_setup');
  }
  mockDb.health = {
    apo_installed: true,
    include_configured: true,
    vst_ready: true,
    mic_writable: true,
    issue: 'none',
    message: null,
  };
  return cloneSnapshot();
}

export async function openDeviceSelector(): Promise<void> {
  if (isTauriRuntime()) {
    await invoke('open_device_selector');
  }
}

export async function openRecordingSettings(): Promise<void> {
  if (isTauriRuntime()) {
    await invoke('open_recording_settings');
  }
}
