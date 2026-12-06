use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ProviderMode {
    Auto,
    WaktuSolat,
    Jakim,
    Aladhan,
    Offline,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DataSourceKind {
    Jakim,
    WaktuSolat,
    Aladhan,
    AdhanOffline,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MonitorTarget {
    Active,
    Primary,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LanguageMode {
    Auto,
    Ms,
    En,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ThemeMode {
    Dark,
    Light,
    System,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MasukAudioMode {
    ShortAdhan,
    FullAdhan,
    SoftChime,
    Silent,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    pub zone_code: String,
    pub zone_name: String,
    pub latitude: f64,
    pub longitude: f64,
    pub country_code: String,
    pub provider_mode: ProviderMode,
    pub monitor_target: MonitorTarget,
    pub respect_dnd: bool,
    pub early_morning_warnings: bool,
    pub mute_all: bool,
    pub masuk_audio: MasukAudioMode,
    pub warning_audio_enabled: bool,
    pub warning_duration_secs: u64,
    pub masuk_auto_hide_secs: u64,
    pub auto_start: bool,
    pub language: LanguageMode,
    pub theme: ThemeMode,
    pub initialized: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            zone_code: "WLY01".to_string(),
            zone_name: "Kuala Lumpur, Putrajaya".to_string(),
            latitude: 3.1390,
            longitude: 101.6869,
            country_code: "MY".to_string(),
            provider_mode: ProviderMode::Auto,
            monitor_target: MonitorTarget::Active,
            respect_dnd: false,
            early_morning_warnings: true,
            mute_all: false,
            masuk_audio: MasukAudioMode::ShortAdhan,
            warning_audio_enabled: true,
            warning_duration_secs: 60,
            masuk_auto_hide_secs: 60,
            auto_start: true,
            language: LanguageMode::Auto,
            theme: ThemeMode::Dark,
            initialized: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrayerDay {
    pub date: String, // YYYY-MM-DD
    pub imsak: String,
    pub subuh: String,  // HH:MM
    pub syuruk: String, // HH:MM
    pub zohor: String,  // HH:MM
    pub asar: String,   // HH:MM
    pub maghrib: String,
    pub isyak: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonthlySchedule {
    pub year: i32,
    pub month: u32,
    pub source: DataSourceKind,
    pub key: String,
    pub days: Vec<PrayerDay>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZoneInfo {
    pub code: &'static str,
    pub state: &'static str,
    pub name: &'static str,
    pub lat: f64,
    pub lon: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AlertKind {
    MasukWaktu,
    Warning30,
    Warning15,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OverlayAlertPayload {
    pub kind: AlertKind,
    pub prayer_key: String,
    pub title_ms: String,
    pub title_en: String,
    pub subtitle_ms: String,
    pub subtitle_en: String,
    pub time_str: String,
    pub auto_hide_secs: u64,
    pub play_audio: bool,
    pub audio_mode: MasukAudioMode,
    pub mute_all: bool,
    pub language: LanguageMode,
    pub theme: ThemeMode,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NextEventInfo {
    pub label: String,
    pub target_time: String,
    pub seconds_remaining: i64,
    pub current_prayer: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSnapshot {
    pub settings: AppSettings,
    pub today: Option<PrayerDay>,
    pub tomorrow_subuh: Option<String>,
    pub active_source: DataSourceKind,
    pub next_event: Option<NextEventInfo>,
    pub status_note: Option<String>,
}
