use crate::models::{AppSettings, MonthlySchedule};
use std::fs;
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

fn app_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("Gagal dapat app_data_dir: {e}"))?;
    fs::create_dir_all(&dir).map_err(|e| format!("Gagal cipta direktori data: {e}"))?;
    Ok(dir)
}

pub fn load_settings(app: &AppHandle) -> AppSettings {
    let Ok(dir) = app_dir(app) else {
        return AppSettings::default();
    };
    let path = dir.join("settings.json");
    match fs::read_to_string(path) {
        Ok(raw) => serde_json::from_str(&raw).unwrap_or_default(),
        Err(_) => AppSettings::default(),
    }
}

pub fn save_settings(app: &AppHandle, settings: &AppSettings) -> Result<(), String> {
    let dir = app_dir(app)?;
    let path = dir.join("settings.json");
    let json = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    fs::write(path, json).map_err(|e| format!("Gagal simpan tetapan: {e}"))
}

pub fn load_cached_month(
    app: &AppHandle,
    year: i32,
    month: u32,
    key: &str,
) -> Option<MonthlySchedule> {
    let dir = app_dir(app).ok()?;
    let safe_key: String = key
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect();
    let path = dir.join(format!("cache_{year}_{month:02}_{safe_key}.json"));
    let raw = fs::read_to_string(path).ok()?;
    serde_json::from_str(&raw).ok()
}

pub fn save_cached_month(app: &AppHandle, schedule: &MonthlySchedule) -> Result<(), String> {
    let dir = app_dir(app)?;
    let safe_key: String = schedule
        .key
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect();
    let path = dir.join(format!(
        "cache_{}_{:02}_{safe_key}.json",
        schedule.year, schedule.month
    ));
    let json = serde_json::to_string(schedule).map_err(|e| e.to_string())?;
    fs::write(path, json).map_err(|e| format!("Gagal simpan cache bulanan: {e}"))
}
