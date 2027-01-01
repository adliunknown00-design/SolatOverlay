mod models;
mod overlay;
mod providers;
mod scheduler;
mod storage;
mod zones;

use crate::models::{
    AlertKind, AppSettings, AppSnapshot, DataSourceKind, OverlayAlertPayload, ZoneInfo,
};
use crate::overlay::{apply_no_activate_style, hide_overlay_window};
use crate::providers::{detect_location_by_ip, migrate_selangor_zone};
use crate::scheduler::{
    compute_next_event, find_day, refresh_schedules, start_scheduler, trigger_overlay_and_toast,
    AppState,
};
use crate::storage::{load_settings, save_settings};
use crate::zones::active_jakim_zones;
use crate::zones::nearest_jakim_zone_for_date;
use chrono::{Duration, Local};
use std::sync::Arc;
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Manager, State, WindowEvent,
};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};
use tauri_plugin_updater::UpdaterExt;

#[tauri::command]
async fn get_snapshot(state: State<'_, Arc<AppState>>) -> Result<AppSnapshot, String> {
    let settings = state.settings.lock().await.clone();
    let cur = state.current_month.lock().await.clone();
    let next_m = state.next_month.lock().await.clone();
    let note = state.status_note.lock().await.clone();

    let now = Local::now().naive_local();
    let today_str = now.date().format("%Y-%m-%d").to_string();
    let tmr_str = (now.date() + Duration::days(1))
        .format("%Y-%m-%d")
        .to_string();

    let active_source = cur
        .as_ref()
        .map(|s| s.source.clone())
        .unwrap_or(DataSourceKind::AdhanOffline);

    let today = cur.as_ref().and_then(|s| find_day(s, &today_str).cloned());
    let tomorrow = cur
        .as_ref()
        .and_then(|s| find_day(s, &tmr_str).cloned())
        .or_else(|| next_m.as_ref().and_then(|s| find_day(s, &tmr_str).cloned()));

    let next_event = today
        .as_ref()
        .and_then(|t| compute_next_event(t, tomorrow.as_ref(), now));

    Ok(AppSnapshot {
        settings,
        today,
        tomorrow_subuh: tomorrow.map(|d| d.subuh),
        active_source,
        next_event,
        status_note: note,
    })
}

#[tauri::command]
fn list_jakim_zones() -> Vec<ZoneInfo> {
    active_jakim_zones()
}

#[tauri::command]
async fn detect_zone_for_coordinates(latitude: f64, longitude: f64) -> Result<ZoneInfo, String> {
    if !latitude.is_finite() || !(-90.0..=90.0).contains(&latitude) {
        return Err("Latitud tidak sah".to_string());
    }
    if !longitude.is_finite() || !(-180.0..=180.0).contains(&longitude) {
        return Err("Longitud tidak sah".to_string());
    }
    match crate::providers::lookup_zone_for_coordinates(latitude, longitude).await {
        Ok(zone) => Ok(zone),
        Err(_) => Ok(nearest_jakim_zone_for_date(
            latitude,
            longitude,
            Local::now().date_naive(),
        )),
    }
}

#[tauri::command]
async fn update_settings(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    new_settings: AppSettings,
) -> Result<AppSnapshot, String> {
    let mut updated = new_settings;
    migrate_selangor_zone(&mut updated).await;
    updated.initialized = true;
    save_settings(&app, &updated)?;

    // Kemas kini auto-start Windows
    let autolaunch = app.autolaunch();
    if updated.auto_start {
        let _ = autolaunch.enable();
    } else {
        let _ = autolaunch.disable();
    }

    *state.settings.lock().await = updated;
    state.fired_keys.lock().await.clear();
    refresh_schedules(&app, &state, true).await;

    get_snapshot(state).await
}

#[tauri::command]
async fn refresh_now(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
) -> Result<AppSnapshot, String> {
    refresh_schedules(&app, &state, true).await;
    get_snapshot(state).await
}

#[tauri::command]
async fn detect_location(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
) -> Result<AppSnapshot, String> {
    let mut s = state.settings.lock().await.clone();
    let location_changed = detect_location_by_ip(&mut s).await;
    let zone_changed = migrate_selangor_zone(&mut s).await;
    if location_changed || zone_changed {
        s.initialized = true;
        save_settings(&app, &s)?;
        *state.settings.lock().await = s;
        refresh_schedules(&app, &state, true).await;
    }
    get_snapshot(state).await
}

#[tauri::command]
async fn toggle_mute(app: AppHandle, state: State<'_, Arc<AppState>>) -> Result<bool, String> {
    let mut s = state.settings.lock().await;
    s.mute_all = !s.mute_all;
    let muted = s.mute_all;
    save_settings(&app, &s)?;
    Ok(muted)
}

#[tauri::command]
fn dismiss_overlay(app: AppHandle) {
    if let Some(win) = app.get_webview_window("overlay") {
        hide_overlay_window(&win);
    }
}

#[tauri::command]
async fn test_overlay(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    kind: String,
) -> Result<(), String> {
    let settings = state.settings.lock().await.clone();
    let payload = match kind.as_str() {
        "warning15" => OverlayAlertPayload {
            kind: AlertKind::Warning15,
            prayer_key: "subuh_end".to_string(),
            title_ms: "15 Minit Terakhir Subuh".to_string(),
            title_en: "Last 15 Minutes of Fajr".to_string(),
            subtitle_ms: "Sebelum Syuruk pada 07:05".to_string(),
            subtitle_en: "Before Sunrise at 07:05".to_string(),
            time_str: "07:05".to_string(),
            auto_hide_secs: settings.warning_duration_secs,
            play_audio: settings.warning_audio_enabled && !settings.mute_all,
            audio_mode: settings.masuk_audio.clone(),
            mute_all: settings.mute_all,
            language: settings.language.clone(),
            theme: settings.theme.clone(),
        },
        _ => OverlayAlertPayload {
            kind: AlertKind::MasukWaktu,
            prayer_key: "zohor".to_string(),
            title_ms: "Masuk Waktu Zohor".to_string(),
            title_en: "Dhuhr Time Has Entered".to_string(),
            subtitle_ms: "Waktu solat Zohor bermula sekarang".to_string(),
            subtitle_en: "Dhuhr prayer starts now".to_string(),
            time_str: "13:15".to_string(),
            auto_hide_secs: settings.masuk_auto_hide_secs,
            play_audio: !settings.mute_all,
            audio_mode: settings.masuk_audio.clone(),
            mute_all: settings.mute_all,
            language: settings.language.clone(),
            theme: settings.theme.clone(),
        },
    };
    trigger_overlay_and_toast(&app, &settings, payload);
    Ok(())
}

fn show_main_window(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.show();
        let _ = win.set_focus();
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            Some(vec!["--minimized"]),
        ))
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .setup(|app| {
            let handle = app.handle().clone();
            let mut settings = load_settings(&handle);
            let first_run = !settings.initialized;

            let state = Arc::new(AppState::new(settings.clone()));
            app.manage(state.clone());

            // Check once at launch. The UI can also request an on-demand check;
            // failures stay non-fatal and are reported by the settings panel.
            let updater_app = handle.clone();
            tauri::async_runtime::spawn(async move {
                if let Ok(updater) = updater_app.updater() {
                    let _ = updater.check().await;
                }
            });

            // Konfigurasi tetingkap overlay tanpa fokus
            if let Some(overlay_win) = app.get_webview_window("overlay") {
                apply_no_activate_style(&overlay_win);
                let ov_clone = overlay_win.clone();
                overlay_win.on_window_event(move |event| {
                    if let WindowEvent::CloseRequested { api, .. } = event {
                        api.prevent_close();
                        hide_overlay_window(&ov_clone);
                    }
                });
            }

            // Kekalkan app di tray apabila tetingkap utama ditutup
            if let Some(main_win) = app.get_webview_window("main") {
                let win_clone = main_win.clone();
                main_win.on_window_event(move |event| {
                    if let WindowEvent::CloseRequested { api, .. } = event {
                        api.prevent_close();
                        let _ = win_clone.hide();
                    }
                });

                // Pada kali pertama dipasang, papar tetingkap utama supaya pengguna nampak zon dikesan
                let launched_minimized = std::env::args().any(|a| a == "--minimized");
                if first_run && !launched_minimized {
                    let _ = main_win.show();
                }
            }

            // Bina System Tray
            let open_item =
                MenuItem::with_id(app, "open", "Buka Jadual Solat", true, None::<&str>)?;
            let mute_item =
                MenuItem::with_id(app, "mute", "Bisu / Nyahbisu Audio", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "Keluar", true, None::<&str>)?;
            let tray_menu = Menu::with_items(app, &[&open_item, &mute_item, &quit_item])?;

            let _tray = TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .tooltip("Solat Overlay")
                .menu(&tray_menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "open" => show_main_window(app),
                    "mute" => {
                        let app_c = app.clone();
                        tauri::async_runtime::spawn(async move {
                            let state = app_c.state::<Arc<AppState>>();
                            let mut s = state.settings.lock().await;
                            s.mute_all = !s.mute_all;
                            let _ = save_settings(&app_c, &s);
                        });
                    }
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        show_main_window(tray.app_handle());
                    }
                })
                .build(app)?;

            // Auto-detect lokasi jika belum pernah initialized
            if first_run {
                let app_init = handle.clone();
                let state_init = state.clone();
                tauri::async_runtime::spawn(async move {
                    if detect_location_by_ip(&mut settings).await {
                        migrate_selangor_zone(&mut settings).await;
                        settings.initialized = true;
                        let _ = save_settings(&app_init, &settings);
                        *state_init.settings.lock().await = settings;
                        refresh_schedules(&app_init, &state_init, true).await;
                    } else {
                        migrate_selangor_zone(&mut settings).await;
                        settings.initialized = true;
                        let _ = save_settings(&app_init, &settings);
                        *state_init.settings.lock().await = settings;
                        refresh_schedules(&app_init, &state_init, true).await;
                    }
                });
            } else {
                let app_init = handle.clone();
                let state_init = state.clone();
                tauri::async_runtime::spawn(async move {
                    let mut settings = state_init.settings.lock().await.clone();
                    if migrate_selangor_zone(&mut settings).await {
                        let _ = save_settings(&app_init, &settings);
                        *state_init.settings.lock().await = settings;
                        refresh_schedules(&app_init, &state_init, true).await;
                    }
                });
            }

            start_scheduler(handle, state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_snapshot,
            list_jakim_zones,
            detect_zone_for_coordinates,
            update_settings,
            refresh_now,
            detect_location,
            toggle_mute,
            dismiss_overlay,
            test_overlay
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
