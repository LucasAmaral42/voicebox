export type VoiceBase = 'male' | 'female';
export type PresetId = 'blue_voice' | 'clean' | 'broadcast' | 'clarity' | 'night';
export type NoiseReduction = 'off' | 'light' | 'strong';

export interface PresetOverrides {
  noise_reduction: NoiseReduction | null;
  warmth: number;
  clarity: number;
}

export interface DeviceInfo {
  guid: string;
  friendly_name: string;
  hardware_id: string | null;
}

export interface Profile {
  id: string;
  name: string;
  voice_base: VoiceBase;
  preset: PresetId;
  preset_overrides: Record<PresetId, PresetOverrides>;
}

export interface AppState {
  schema_version: number;
  enabled: boolean;
  device: DeviceInfo | null;
  active_profile_id: string;
  profiles: Profile[];
}

export interface CaptureEndpointInfo {
  guid: string;
  friendly_name: string;
  hardware_id: string | null;
  sample_rate_hz: number;
  channels: number;
  is_active: boolean;
  is_muted: boolean;
  apo_installed: boolean;
  disable_sysfx: boolean;
}

export type ApoHealthIssue =
  | 'none'
  | 'apo_missing'
  | 'device_unlinked'
  | 'sysfx_disabled'
  | 'acl_error'
  | 'usb_port_changed'
  | 'sample_rate_mismatch';

export interface ApoHealthStatus {
  apo_installed: boolean;
  include_configured: boolean;
  vst_ready: boolean;
  mic_writable: boolean;
  issue: ApoHealthIssue;
  message: string | null;
}

export interface UpdateInfo {
  available: boolean;
  version: string;
  notes: string | null;
}

export type VoiceTestPhase = 'idle' | 'recording' | 'playing';

export interface VoiceTestState {
  phase: VoiceTestPhase;
  seconds_elapsed: number;
  max_seconds: number;
  stale: boolean;
}

export interface VuLevel {
  rms_db: number;
  peak_db: number;
  clipping: boolean;
}

export interface AppSnapshot {
  state: AppState;
  endpoints: CaptureEndpointInfo[];
  health: ApoHealthStatus;
  autostart_enabled: boolean;
  app_version: string;
  update: UpdateInfo | null;
}

export interface PresetMeta {
  id: PresetId;
  label: string;
  subtitle: string;
  defaultNoiseReduction: NoiseReduction;
}

export const PRESET_LIST: PresetMeta[] = [
  {
    id: 'blue_voice',
    label: 'Emissor 1',
    subtitle: 'Studio Broadcast · Limpeza + Presença',
    defaultNoiseReduction: 'strong',
  },
  {
    id: 'clean',
    label: 'Limpo',
    subtitle: 'Natural p/ dia a dia',
    defaultNoiseReduction: 'light',
  },
  {
    id: 'broadcast',
    label: 'Broadcast',
    subtitle: 'Encorpado / Rádio',
    defaultNoiseReduction: 'light',
  },
  {
    id: 'clarity',
    label: 'Clareza',
    subtitle: 'Destaque em jogos',
    defaultNoiseReduction: 'light',
  },
  {
    id: 'night',
    label: 'Noite',
    subtitle: 'Falar baixo',
    defaultNoiseReduction: 'strong',
  },
];

export const DEFAULT_OVERRIDES: PresetOverrides = {
  noise_reduction: null,
  warmth: 0,
  clarity: 0,
};
