use crate::models::{
    AlertKind, AppSettings, MonthlySchedule, NextEventInfo, OverlayAlertPayload, PrayerDay,
};
use crate::overlay::{
    is_focus_assist_quiet, is_foreground_exclusive_fullscreen, show_overlay_top_right,
};
use crate::providers::get_or_fetch_month;
use chrono::{Datelike, Duration, Local, NaiveDate, NaiveDateTime, NaiveTime};
use std::collections::HashSet;
use std::sync::Arc;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_notification::NotificationExt;
use tokio::sync::Mutex;

pub struct AppState {
    pub settings: Mutex<AppSettings>,
    pub current_month: Mutex<Option<MonthlySchedule>>,
    pub next_month: Mutex<Option<MonthlySchedule>>,
    pub status_note: Mutex<Option<String>>,
    pub fired_keys: Mutex<HashSet<String>>,
}

impl AppState {
    pub fn new(settings: AppSettings) -> Self {
        Self {
            settings: Mutex::new(settings),
            current_month: Mutex::new(None),
            next_month: Mutex::new(None),
            status_note: Mutex::new(None),
            fired_keys: Mutex::new(HashSet::new()),
        }
    }
}

fn parse_dt(date_str: &str, hhmm: &str) -> Option<NaiveDateTime> {
    let d = NaiveDate::parse_from_str(date_str, "%Y-%m-%d").ok()?;
    let t = NaiveTime::parse_from_str(hhmm, "%H:%M").ok()?;
    Some(NaiveDateTime::new(d, t))
}

pub async fn refresh_schedules(
    app: &AppHandle,
    state: &Arc<AppState>,
    force_refresh: bool,
) -> (Option<MonthlySchedule>, Option<MonthlySchedule>) {
    let settings = state.settings.lock().await.clone();
    let now = Local::now().date_naive();
    let (cur_sched, note) =
        get_or_fetch_month(app, &settings, now.year(), now.month(), force_refresh).await;

    let next_m_date = if now.month() == 12 {
        NaiveDate::from_ymd_opt(now.year() + 1, 1, 1).unwrap()
    } else {
        NaiveDate::from_ymd_opt(now.year(), now.month() + 1, 1).unwrap()
    };
    let (next_sched, _) = get_or_fetch_month(
        app,
        &settings,
        next_m_date.year(),
        next_m_date.month(),
        force_refresh,
    )
    .await;

    *state.current_month.lock().await = Some(cur_sched.clone());
    *state.next_month.lock().await = Some(next_sched.clone());
    *state.status_note.lock().await = note;

    (Some(cur_sched), Some(next_sched))
}

pub fn find_day<'a>(sched: &'a MonthlySchedule, date_str: &str) -> Option<&'a PrayerDay> {
    sched.days.iter().find(|d| d.date == date_str)
}

pub fn compute_next_event(
    today: &PrayerDay,
    tomorrow: Option<&PrayerDay>,
    now: NaiveDateTime,
) -> Option<NextEventInfo> {
    let entries = [
        ("Subuh", &today.subuh, "Isyak"),
        ("Syuruk", &today.syuruk, "Subuh"),
        ("Zohor", &today.zohor, "Syuruk"),
        ("Asar", &today.asar, "Zohor"),
        ("Maghrib", &today.maghrib, "Asar"),
        ("Isyak", &today.isyak, "Maghrib"),
    ];

    for (label, time_str, current_p) in entries {
        if let Some(dt) = parse_dt(&today.date, time_str) {
            if dt > now {
                return Some(NextEventInfo {
                    label: label.to_string(),
                    target_time: time_str.clone(),
                    seconds_remaining: (dt - now).num_seconds(),
                    current_prayer: current_p.to_string(),
                });
            }
        }
    }

    if let Some(tmr) = tomorrow {
        if let Some(dt) = parse_dt(&tmr.date, &tmr.subuh) {
            return Some(NextEventInfo {
                label: "Subuh".to_string(),
                target_time: tmr.subuh.clone(),
                seconds_remaining: (dt - now).num_seconds(),
                current_prayer: "Isyak".to_string(),
            });
        }
    }
    None
}

pub fn trigger_overlay_and_toast(
    app: &AppHandle,
    settings: &AppSettings,
    payload: OverlayAlertPayload,
) {
    if settings.respect_dnd && is_focus_assist_quiet() {
        return;
    }

    // Hantar Windows Toast asli sebagai sandaran untuk Exclusive Fullscreen atau rekod sistem
    let toast_title = match settings.language {
        crate::models::LanguageMode::En => &payload.title_en,
        _ => &payload.title_ms,
    };
    let toast_body = match settings.language {
        crate::models::LanguageMode::En => &payload.subtitle_en,
        _ => &payload.subtitle_ms,
    };

    if is_foreground_exclusive_fullscreen() {
        let _ = app
            .notification()
            .builder()
            .title(toast_title)
            .body(toast_body)
            .show();
    }

    if let Some(overlay_win) = app.get_webview_window("overlay") {
        let _ = overlay_win.emit("solat-alert", &payload);
        show_overlay_top_right(&overlay_win, &settings.monitor_target);
        // Pastikan tetingkap overlay juga boleh menerima klik terus pada Windows
        let _ = overlay_win.set_ignore_cursor_events(false);
    }
}

struct ScheduledTrigger {
    key: String,
    at: NaiveDateTime,
    kind: AlertKind,
    prayer_key: String,
    title_ms: String,
    title_en: String,
    subtitle_ms: String,
    subtitle_en: String,
    time_str: String,
}

fn build_day_triggers(
    today: &PrayerDay,
    tomorrow: Option<&PrayerDay>,
    early_morning_warnings: bool,
) -> Vec<ScheduledTrigger> {
    let mut list = Vec::new();

    // 5 waktu fardu masuk waktu
    let masuk_items = [
        ("subuh", "Subuh", "Fajr", &today.subuh),
        ("zohor", "Zohor", "Dhuhr", &today.zohor),
        ("asar", "Asar", "Asr", &today.asar),
        ("maghrib", "Maghrib", "Maghrib", &today.maghrib),
        ("isyak", "Isyak", "Isha", &today.isyak),
    ];

    for (pkey, ms_name, en_name, tstr) in masuk_items {
        if let Some(dt) = parse_dt(&today.date, tstr) {
            list.push(ScheduledTrigger {
                key: format!("{}:masuk:{pkey}", today.date),
                at: dt,
                kind: AlertKind::MasukWaktu,
                prayer_key: pkey.to_string(),
                title_ms: format!("Masuk Waktu {ms_name}"),
                title_en: format!("{en_name} Time Has Entered"),
                subtitle_ms: format!("Waktu solat {ms_name} bermula pada {tstr}"),
                subtitle_en: format!("{en_name} prayer starts at {tstr}"),
                time_str: tstr.clone(),
            });
        }
    }

    // Penamat waktu (30m & 15m terakhir sebelum waktu berikutnya termasuk Syuruk dan Subuh esok)
    let mut end_targets: Vec<(&str, &str, &str, &str, &str, NaiveDateTime, bool)> = Vec::new();
    if let Some(dt) = parse_dt(&today.date, &today.syuruk) {
        end_targets.push(("subuh_end", "Subuh", "Fajr", "Syuruk", "Sunrise", dt, false));
    }
    if let Some(dt) = parse_dt(&today.date, &today.asar) {
        end_targets.push(("zohor_end", "Zohor", "Dhuhr", "Asar", "Asr", dt, false));
    }
    if let Some(dt) = parse_dt(&today.date, &today.maghrib) {
        end_targets.push(("asar_end", "Asar", "Asr", "Maghrib", "Maghrib", dt, false));
    }
    if let Some(dt) = parse_dt(&today.date, &today.isyak) {
        end_targets.push(("maghrib_end", "Maghrib", "Maghrib", "Isyak", "Isha", dt, false));
    }
    // Isyak berakhir sebelum Subuh hari ini (awal pagi) dan sebelum Subuh esok
    if let Some(dt) = parse_dt(&today.date, &today.subuh) {
        end_targets.push(("isyak_end_today", "Isyak", "Isha", "Subuh", "Fajr", dt, true));
    }
    if let Some(tmr) = tomorrow {
        if let Some(dt) = parse_dt(&tmr.date, &tmr.subuh) {
            end_targets.push(("isyak_end_tmr", "Isyak", "Isha", "Subuh", "Fajr", dt, true));
        }
    }

    for (ekey, cur_ms, cur_en, next_ms, next_en, end_dt, is_early_morning) in end_targets {
        if is_early_morning && !early_morning_warnings {
            continue;
        }
        let end_str = end_dt.format("%H:%M").to_string();
        for (mins, kind) in [(30, AlertKind::Warning30), (15, AlertKind::Warning15)] {
            let trig_dt = end_dt - Duration::minutes(mins);
            list.push(ScheduledTrigger {
                key: format!("{}:w{mins}:{ekey}", trig_dt.date()),
                at: trig_dt,
                kind,
                prayer_key: ekey.to_string(),
                title_ms: format!("{mins} Minit Terakhir {cur_ms}"),
                title_en: format!("Last {mins} Minutes of {cur_en}"),
                subtitle_ms: format!("Sebelum {next_ms} pada {end_str}"),
                subtitle_en: format!("Before {next_en} at {end_str}"),
                time_str: end_str.clone(),
            });
        }
    }

    list
}

pub fn start_scheduler(app: AppHandle, state: Arc<AppState>) {
    tauri::async_runtime::spawn(async move {
        // Muat jadual permulaan
        refresh_schedules(&app, &state, false).await;

        let mut last_date = Local::now().date_naive();

        loop {
            tokio::time::sleep(std::time::Duration::from_secs(10)).await;

            let now = Local::now().naive_local();
            if now.date() != last_date {
                last_date = now.date();
                state.fired_keys.lock().await.clear();
                refresh_schedules(&app, &state, false).await;
            }

            let settings = state.settings.lock().await.clone();
            let cur_opt = state.current_month.lock().await.clone();
            let next_opt = state.next_month.lock().await.clone();

            let Some(cur_sched) = cur_opt else {
                continue;
            };

            let today_str = now.date().format("%Y-%m-%d").to_string();
            let tmr_str = (now.date() + Duration::days(1))
                .format("%Y-%m-%d")
                .to_string();

            let Some(today) = find_day(&cur_sched, &today_str) else {
                continue;
            };
            let tomorrow = find_day(&cur_sched, &tmr_str)
                .or_else(|| next_opt.as_ref().and_then(|ns| find_day(ns, &tmr_str)));

            let triggers = build_day_triggers(today, tomorrow, settings.early_morning_warnings);

            for trig in triggers {
                let diff = (now - trig.at).num_seconds();
                // Tetingkap pencetus 0..=45 saat supaya tidak terlepas walaupun sleep 10s
                if (0..=45).contains(&diff) {
                    let mut fired = state.fired_keys.lock().await;
                    if fired.contains(&trig.key) {
                        continue;
                    }
                    fired.insert(trig.key.clone());
                    drop(fired);

                    let (auto_hide, play_audio) = match trig.kind {
                        AlertKind::MasukWaktu => {
                            (settings.masuk_auto_hide_secs, !settings.mute_all)
                        }
                        AlertKind::Warning30 | AlertKind::Warning15 => (
                            settings.warning_duration_secs,
                            settings.warning_audio_enabled && !settings.mute_all,
                        ),
                    };

                    let payload = OverlayAlertPayload {
                        kind: trig.kind,
                        prayer_key: trig.prayer_key,
                        title_ms: trig.title_ms,
                        title_en: trig.title_en,
                        subtitle_ms: trig.subtitle_ms,
                        subtitle_en: trig.subtitle_en,
                        time_str: trig.time_str,
                        auto_hide_secs: auto_hide,
                        play_audio,
                        audio_mode: settings.masuk_audio.clone(),
                        mute_all: settings.mute_all,
                        language: settings.language.clone(),
                        theme: settings.theme.clone(),
                    };

                    trigger_overlay_and_toast(&app, &settings, payload);
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_day(date: &str) -> PrayerDay {
        PrayerDay {
            date: date.to_string(),
            imsak: "05:40".to_string(),
            subuh: "05:50".to_string(),
            syuruk: "07:05".to_string(),
            zohor: "13:15".to_string(),
            asar: "16:35".to_string(),
            maghrib: "19:20".to_string(),
            isyak: "20:30".to_string(),
        }
    }

    #[test]
    fn triggers_include_early_morning_when_enabled() {
        let today = sample_day("2026-12-05");
        let tomorrow = sample_day("2026-12-06");
        let with_early = build_day_triggers(&today, Some(&tomorrow), true);
        let without_early = build_day_triggers(&today, Some(&tomorrow), false);

        assert!(with_early.iter().any(|t| t.key == "2026-12-05:w30:subuh_end"));
        assert!(with_early.iter().any(|t| t.key == "2026-12-06:w15:isyak_end_tmr"));
        assert!(without_early.iter().any(|t| t.key == "2026-12-05:w30:subuh_end"));
        assert!(!without_early.iter().any(|t| t.key == "2026-12-06:w15:isyak_end_tmr"));
        assert!(without_early.iter().any(|t| t.key == "2026-12-05:masuk:zohor"));
    }

    #[test]
    fn next_event_rolls_over_to_tomorrow_subuh() {
        let today = sample_day("2026-12-05");
        let tomorrow = sample_day("2026-12-06");
        let now = NaiveDateTime::new(
            NaiveDate::from_ymd_opt(2026, 12, 5).unwrap(),
            NaiveTime::from_hms_opt(21, 0, 0).unwrap(),
        );
        let next = compute_next_event(&today, Some(&tomorrow), now).unwrap();
        assert_eq!(next.label, "Subuh");
        assert_eq!(next.target_time, "05:50");
        assert_eq!(next.current_prayer, "Isyak");
        assert_eq!(next.seconds_remaining, 8 * 3600 + 50 * 60);
    }
}
