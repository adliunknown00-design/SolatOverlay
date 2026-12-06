export type ProviderMode = "auto" | "waktu_solat" | "jakim" | "aladhan" | "offline";
export type DataSourceKind = "jakim" | "waktu_solat" | "aladhan" | "adhan_offline";
export type MonitorTarget = "active" | "primary";
export type LanguageMode = "auto" | "ms" | "en";
export type ThemeMode = "dark" | "light" | "system";
export type MasukAudioMode = "short_adhan" | "full_adhan" | "soft_chime" | "silent";

export interface AppSettings {
  zone_code: string;
  zone_name: string;
  latitude: number;
  longitude: number;
  country_code: string;
  provider_mode: ProviderMode;
  monitor_target: MonitorTarget;
  respect_dnd: boolean;
  early_morning_warnings: boolean;
  mute_all: boolean;
  masuk_audio: MasukAudioMode;
  warning_audio_enabled: boolean;
  warning_duration_secs: number;
  masuk_auto_hide_secs: number;
  auto_start: boolean;
  language: LanguageMode;
  theme: ThemeMode;
  initialized: boolean;
}

export interface PrayerDay {
  date: string;
  imsak: string;
  subuh: string;
  syuruk: string;
  zohor: string;
  asar: string;
  maghrib: string;
  isyak: string;
}

export interface ZoneInfo {
  code: string;
  state: string;
  name: string;
  lat: number;
  lon: number;
}

export interface NextEventInfo {
  label: string;
  target_time: string;
  seconds_remaining: number;
  current_prayer: string;
}

export interface AppSnapshot {
  settings: AppSettings;
  today: PrayerDay | null;
  tomorrow_subuh: string | null;
  active_source: DataSourceKind;
  next_event: NextEventInfo | null;
  status_note: string | null;
}

export interface OverlayAlertPayload {
  kind: "masuk_waktu" | "warning30" | "warning15";
  prayer_key: string;
  title_ms: string;
  title_en: string;
  subtitle_ms: string;
  subtitle_en: string;
  time_str: string;
  auto_hide_secs: number;
  play_audio: boolean;
  audio_mode: MasukAudioMode;
  mute_all: boolean;
  language: LanguageMode;
  theme: ThemeMode;
}

export function resolveLang(mode: LanguageMode): "ms" | "en" {
  if (mode === "ms" || mode === "en") return mode;
  return navigator.language.toLowerCase().startsWith("ms") ? "ms" : "en";
}

export function applyTheme(mode: ThemeMode) {
  let effective: "dark" | "light" = "dark";
  if (mode === "light") effective = "light";
  else if (mode === "system") {
    effective = window.matchMedia("(prefers-color-scheme: light)").matches ? "light" : "dark";
  }
  document.documentElement.setAttribute("data-theme", effective);
}
