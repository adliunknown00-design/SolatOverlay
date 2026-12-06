use crate::models::{AppSettings, DataSourceKind, MonthlySchedule, PrayerDay, ProviderMode};
use crate::storage::{load_cached_month, save_cached_month};
use crate::zones::nearest_jakim_zone;
use chrono::{Datelike, Duration, Local, NaiveDate};
use salah::{Coordinates, Madhab, Method, Parameters, Prayer, PrayerSchedule};
use serde::Deserialize;
use std::time::Duration as StdDuration;
use tauri::AppHandle;

#[derive(Debug, Deserialize)]
struct JakimResponse {
    #[serde(rename = "prayerTime")]
    prayer_time: Option<Vec<JakimDayRaw>>,
    status: Option<String>,
}

#[derive(Debug, Deserialize)]
struct JakimDayRaw {
    date: String, // e.g. "05-Dec-2026"
    imsak: String,
    fajr: String,
    syuruk: String,
    dhuhr: String,
    asr: String,
    maghrib: String,
    isha: String,
}

#[derive(Debug, Deserialize)]
struct AladhanResponse {
    data: Option<Vec<AladhanDayRaw>>,
}

#[derive(Debug, Deserialize)]
struct AladhanDayRaw {
    date: AladhanDateWrap,
    timings: AladhanTimings,
}

#[derive(Debug, Deserialize)]
struct AladhanDateWrap {
    gregorian: AladhanGregorian,
}

#[derive(Debug, Deserialize)]
struct AladhanGregorian {
    date: String, // DD-MM-YYYY
}

#[derive(Debug, Deserialize)]
struct AladhanTimings {
    #[serde(rename = "Imsak")]
    imsak: String,
    #[serde(rename = "Fajr")]
    fajr: String,
    #[serde(rename = "Sunrise")]
    sunrise: String,
    #[serde(rename = "Dhuhr")]
    dhuhr: String,
    #[serde(rename = "Asr")]
    asr: String,
    #[serde(rename = "Maghrib")]
    maghrib: String,
    #[serde(rename = "Isha")]
    isha: String,
}

#[derive(Debug, Deserialize)]
struct IpApiResponse {
    country_code: Option<String>,
    latitude: Option<f64>,
    longitude: Option<f64>,
    city: Option<String>,
}

fn trim_hhmm(raw: &str) -> String {
    let clean = raw.split_whitespace().next().unwrap_or(raw).trim();
    let parts: Vec<&str> = clean.split(':').collect();
    if parts.len() >= 2 {
        format!("{:0>2}:{:0>2}", parts[0], parts[1])
    } else {
        clean.to_string()
    }
}

fn parse_jakim_date(raw: &str) -> Option<String> {
    NaiveDate::parse_from_str(raw.trim(), "%d-%b-%Y")
        .ok()
        .map(|d| d.format("%Y-%m-%d").to_string())
}

fn parse_aladhan_date(raw: &str) -> Option<String> {
    NaiveDate::parse_from_str(raw.trim(), "%d-%m-%Y")
        .ok()
        .map(|d| d.format("%Y-%m-%d").to_string())
}

fn cache_key(settings: &AppSettings) -> String {
    match settings.provider_mode {
        ProviderMode::WaktuSolat => format!("waktusolat_{}", settings.zone_code),
        ProviderMode::Jakim => format!("jakim_{}", settings.zone_code),
        ProviderMode::Aladhan => format!("aladhan_{:.2}_{:.2}", settings.latitude, settings.longitude),
        ProviderMode::Offline => format!("offline_{:.2}_{:.2}", settings.latitude, settings.longitude),
        ProviderMode::Auto => {
            if settings.country_code.eq_ignore_ascii_case("MY") {
                format!("auto_my_{}", settings.zone_code)
            } else {
                format!("auto_global_{:.2}_{:.2}", settings.latitude, settings.longitude)
            }
        }
    }
}

pub async fn detect_location_by_ip(settings: &mut AppSettings) -> bool {
    let client = match reqwest::Client::builder()
        .timeout(StdDuration::from_secs(6))
        .build()
    {
        Ok(c) => c,
        Err(_) => return false,
    };

    let Ok(resp) = client
        .get("https://ipapi.co/json/")
        .header("User-Agent", "SolatOverlay/0.1")
        .send()
        .await
    else {
        return false;
    };

    let Ok(data) = resp.json::<IpApiResponse>().await else {
        return false;
    };

    if let (Some(lat), Some(lon)) = (data.latitude, data.longitude) {
        settings.latitude = lat;
        settings.longitude = lon;
        let cc = data.country_code.unwrap_or_else(|| "MY".to_string());
        settings.country_code = cc.clone();
        if cc.eq_ignore_ascii_case("MY") {
            let z = nearest_jakim_zone(lat, lon);
            settings.zone_code = z.code.to_string();
            settings.zone_name = format!("{} - {}", z.state, z.name);
        } else {
            settings.zone_code = "INTL".to_string();
            settings.zone_name = data.city.unwrap_or_else(|| format!("{lat:.2}, {lon:.2}"));
        }
        return true;
    }
    false
}

async fn fetch_jakim_month(zone: &str, year: i32, month: u32) -> Result<MonthlySchedule, String> {
    let client = reqwest::Client::builder()
        .timeout(StdDuration::from_secs(10))
        .build()
        .map_err(|e| e.to_string())?;

    let url = format!(
        "https://www.e-solat.gov.my/index.php?r=esolatApi/takwimsolat&period=month&zone={zone}&year={year}&month={month:02}"
    );
    let resp = client
        .get(&url)
        .header("User-Agent", "SolatOverlay/0.1")
        .send()
        .await
        .map_err(|e| format!("Ralat rangkaian JAKIM: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!("Status JAKIM HTTP {}", resp.status()));
    }

    let body: JakimResponse = resp
        .json()
        .await
        .map_err(|e| format!("Ralat JSON JAKIM: {e}"))?;

    if body.status.as_deref() != Some("OK!") && body.prayer_time.as_ref().is_none_or(|v| v.is_empty()) {
        return Err("JAKIM tidak memulangkan data sah".to_string());
    }

    let raw_days = body.prayer_time.unwrap_or_default();
    let mut days = Vec::with_capacity(raw_days.len());
    for d in raw_days {
        let Some(date) = parse_jakim_date(&d.date) else {
            continue;
        };
        days.push(PrayerDay {
            date,
            imsak: trim_hhmm(&d.imsak),
            subuh: trim_hhmm(&d.fajr),
            syuruk: trim_hhmm(&d.syuruk),
            zohor: trim_hhmm(&d.dhuhr),
            asar: trim_hhmm(&d.asr),
            maghrib: trim_hhmm(&d.maghrib),
            isyak: trim_hhmm(&d.isha),
        });
    }

    if days.is_empty() {
        return Err("Tiada hari dalam jadual JAKIM".to_string());
    }

    Ok(MonthlySchedule {
        year,
        month,
        source: DataSourceKind::WaktuSolat,
        key: format!("jakim_{zone}"),
        days,
    })
}

async fn fetch_waktu_solat_month(zone: &str, year: i32, month: u32) -> Result<MonthlySchedule, String> {
    let client = reqwest::Client::builder()
        .timeout(StdDuration::from_secs(10))
        .build()
        .map_err(|e| e.to_string())?;
    let url = format!("https://api.waktusolat.app/solat/{zone}?year={year}&month={month}");
    let resp = client.get(&url)
        .header("User-Agent", "SolatOverlay/0.1")
        .send().await.map_err(|e| format!("Ralat rangkaian Waktu Solat API: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("Status Waktu Solat API HTTP {}", resp.status()));
    }
    let body: JakimResponse = resp.json().await
        .map_err(|e| format!("Ralat JSON Waktu Solat API: {e}"))?;
    let raw_days = body.prayer_time.unwrap_or_default();
    let days = raw_days.into_iter().filter_map(|d| {
        let date = parse_jakim_date(&d.date)?;
        Some(PrayerDay {
            date,
            imsak: trim_hhmm(&d.imsak),
            subuh: trim_hhmm(&d.fajr),
            syuruk: trim_hhmm(&d.syuruk),
            zohor: trim_hhmm(&d.dhuhr),
            asar: trim_hhmm(&d.asr),
            maghrib: trim_hhmm(&d.maghrib),
            isyak: trim_hhmm(&d.isha),
        })
    }).collect::<Vec<_>>();
    if days.is_empty() {
        return Err("Waktu Solat API tidak memulangkan jadual yang sah".to_string());
    }
    Ok(MonthlySchedule { year, month, source: DataSourceKind::Jakim, key: format!("waktusolat_{zone}"), days })
}

async fn fetch_aladhan_month(
    lat: f64,
    lon: f64,
    year: i32,
    month: u32,
) -> Result<MonthlySchedule, String> {
    let client = reqwest::Client::builder()
        .timeout(StdDuration::from_secs(10))
        .build()
        .map_err(|e| e.to_string())?;

    let url = format!(
        "https://api.aladhan.com/v1/calendar/{year}/{month}?latitude={lat}&longitude={lon}&method=17"
    );
    let resp = client
        .get(&url)
        .header("User-Agent", "SolatOverlay/0.1")
        .send()
        .await
        .map_err(|e| format!("Ralat rangkaian Aladhan: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!("Status Aladhan HTTP {}", resp.status()));
    }

    let body: AladhanResponse = resp
        .json()
        .await
        .map_err(|e| format!("Ralat JSON Aladhan: {e}"))?;

    let raw_days = body.data.unwrap_or_default();
    let mut days = Vec::with_capacity(raw_days.len());
    for d in raw_days {
        let Some(date) = parse_aladhan_date(&d.date.gregorian.date) else {
            continue;
        };
        days.push(PrayerDay {
            date,
            imsak: trim_hhmm(&d.timings.imsak),
            subuh: trim_hhmm(&d.timings.fajr),
            syuruk: trim_hhmm(&d.timings.sunrise),
            zohor: trim_hhmm(&d.timings.dhuhr),
            asar: trim_hhmm(&d.timings.asr),
            maghrib: trim_hhmm(&d.timings.maghrib),
            isyak: trim_hhmm(&d.timings.isha),
        });
    }

    if days.is_empty() {
        return Err("Tiada hari dalam jadual Aladhan".to_string());
    }

    Ok(MonthlySchedule {
        year,
        month,
        source: DataSourceKind::Aladhan,
        key: format!("aladhan_{lat:.2}_{lon:.2}"),
        days,
    })
}

pub fn compute_offline_month(lat: f64, lon: f64, year: i32, month: u32) -> MonthlySchedule {
    let coords = Coordinates::new(lat, lon);
    // Parameter rasmi JAKIM: Subuh 20 deg, Isyak 18 deg, Mazhab Shafi
    let mut params: Parameters = Method::Singapore.parameters();
    params.fajr_angle = 20.0;
    params.isha_angle = 18.0;
    params.madhab = Madhab::Shafi;

    let offset = Local::now().offset().clone();
    let start = NaiveDate::from_ymd_opt(year, month, 1).unwrap();
    let mut days = Vec::with_capacity(31);
    let mut cur = start;

    while cur.month() == month {
        let times = PrayerSchedule::new()
            .on(cur)
            .for_location(coords)
            .with_configuration(params)
            .calculate();

        if let Ok(t) = times {
            let fmt = |p: Prayer| -> String {
                t.time(p).with_timezone(&offset).format("%H:%M").to_string()
            };
            let subuh_dt = t.time(Prayer::Fajr).with_timezone(&offset);
            let imsak_dt = subuh_dt - Duration::minutes(10);
            days.push(PrayerDay {
                date: cur.format("%Y-%m-%d").to_string(),
                imsak: imsak_dt.format("%H:%M").to_string(),
                subuh: fmt(Prayer::Fajr),
                syuruk: fmt(Prayer::Sunrise),
                zohor: fmt(Prayer::Dhuhr),
                asar: fmt(Prayer::Asr),
                maghrib: fmt(Prayer::Maghrib),
                isyak: fmt(Prayer::Isha),
            });
        }

        cur += Duration::days(1);
    }

    MonthlySchedule {
        year,
        month,
        source: DataSourceKind::AdhanOffline,
        key: format!("offline_{lat:.2}_{lon:.2}"),
        days,
    }
}

pub async fn get_or_fetch_month(
    app: &AppHandle,
    settings: &AppSettings,
    year: i32,
    month: u32,
    force_refresh: bool,
) -> (MonthlySchedule, Option<String>) {
    let key = cache_key(settings);

    if !force_refresh {
        if let Some(cached) = load_cached_month(app, year, month, &key) {
            return (cached, None);
        }
    }

    let mut note: Option<String> = None;
    let fetched = match settings.provider_mode {
        ProviderMode::WaktuSolat => fetch_waktu_solat_month(&settings.zone_code, year, month).await,
        ProviderMode::Offline => {
            Ok(compute_offline_month(settings.latitude, settings.longitude, year, month))
        }
        ProviderMode::Jakim => fetch_jakim_month(&settings.zone_code, year, month).await,
        ProviderMode::Aladhan => {
            fetch_aladhan_month(settings.latitude, settings.longitude, year, month).await
        }
        ProviderMode::Auto => {
            if settings.country_code.eq_ignore_ascii_case("MY") {
                match fetch_waktu_solat_month(&settings.zone_code, year, month).await {
                    Ok(s) => Ok(s),
                    Err(err_api) => match fetch_jakim_month(&settings.zone_code, year, month).await {
                        Ok(s) => {
                            note = Some(format!("Waktu Solat API gagal ({err_api}). Menggunakan JAKIM e-Solat sebagai sandaran."));
                            Ok(s)
                        }
                        Err(err_jakim) => {
                            note = Some(format!("Waktu Solat API dan JAKIM gagal ({err_api}; {err_jakim}). Menggunakan kiraan luar talian."));
                            Err(err_jakim)
                        }
                    }
                }
            } else {
                match fetch_aladhan_month(settings.latitude, settings.longitude, year, month).await {
                    Ok(s) => Ok(s),
                    Err(err_aladhan) => {
                        note = Some(format!(
                            "Aladhan gagal ({err_aladhan}). Guna sandaran luar talian."
                        ));
                        Err(err_aladhan)
                    }
                }
            }
        }
    };

    let mut schedule = match fetched {
        Ok(s) => s,
        Err(err) => {
            if note.is_none() {
                note = Some(format!("{err}. Beralih ke pengiraan luar talian (Adhan)."));
            }
            compute_offline_month(settings.latitude, settings.longitude, year, month)
        }
    };

    schedule.key = key;
    let _ = save_cached_month(app, &schedule);
    (schedule, note)
}
