use crate::models::{
    AppSettings, DataSourceKind, MonthlySchedule, PrayerDay, ProviderMode, ZoneInfo,
};
use crate::storage::{load_cached_month, save_cached_month};
use crate::zones::{active_jakim_zones, nearest_jakim_zone};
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

fn cache_catalog_for_date(date: NaiveDate) -> &'static str {
    if date >= NaiveDate::from_ymd_opt(2027, 1, 1).unwrap() {
        "2027"
    } else {
        "legacy"
    }
}

fn cache_key_for_date(settings: &AppSettings, date: NaiveDate) -> String {
    let zone_catalog = cache_catalog_for_date(date);
    match settings.provider_mode {
        ProviderMode::WaktuSolat => format!("waktusolat_{zone_catalog}_{}", settings.zone_code),
        ProviderMode::Jakim => format!("jakim_{zone_catalog}_{}", settings.zone_code),
        ProviderMode::Aladhan => {
            format!("aladhan_{:.2}_{:.2}", settings.latitude, settings.longitude)
        }
        ProviderMode::Offline => {
            format!("offline_{:.2}_{:.2}", settings.latitude, settings.longitude)
        }
        ProviderMode::Auto => {
            if settings.country_code.eq_ignore_ascii_case("MY") {
                format!("auto_my_{zone_catalog}_{}", settings.zone_code)
            } else {
                format!(
                    "auto_global_{:.2}_{:.2}",
                    settings.latitude, settings.longitude
                )
            }
        }
    }
}

fn cache_key(settings: &AppSettings) -> String {
    cache_key_for_date(settings, Local::now().date_naive())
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
        let cc = data.country_code.unwrap_or_else(|| "MY".to_string());
        let detected_zone = if cc.eq_ignore_ascii_case("MY") {
            match lookup_zone_for_coordinates(lat, lon).await {
                Ok(zone) => Some(zone),
                Err(_) => Some(nearest_jakim_zone(lat, lon)),
            }
        } else {
            None
        };
        settings.latitude = lat;
        settings.longitude = lon;
        settings.country_code = cc.clone();
        if cc.eq_ignore_ascii_case("MY") {
            if let Some(z) = detected_zone {
                settings.zone_code = z.code.to_string();
                settings.zone_name = format!("{} - {}", z.state, z.name);
            }
        } else {
            settings.zone_code = "INTL".to_string();
            settings.zone_name = data.city.unwrap_or_else(|| format!("{lat:.2}, {lon:.2}"));
        }
        return true;
    }
    false
}

pub async fn lookup_zone_for_coordinates(lat: f64, lon: f64) -> Result<ZoneInfo, String> {
    #[derive(Deserialize)]
    struct ApiZone {
        zone: String,
    }

    let client = reqwest::Client::builder()
        .timeout(StdDuration::from_secs(5))
        .build()
        .map_err(|e| e.to_string())?;
    let response = client
        .get(format!("https://api.waktusolat.app/zones/{lat}/{lon}"))
        .header("User-Agent", "SolatOverlay/0.1")
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !response.status().is_success() {
        return Err(format!("Zone lookup returned HTTP {}", response.status()));
    }
    let api_zone: ApiZone = response.json().await.map_err(|e| e.to_string())?;
    active_jakim_zones()
        .into_iter()
        .find(|zone| zone.code == api_zone.zone)
        .ok_or_else(|| format!("Unknown JAKIM zone {}", api_zone.zone))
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

    if body.status.as_deref() != Some("OK!")
        && body.prayer_time.as_ref().is_none_or(|v| v.is_empty())
    {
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
        source: DataSourceKind::Jakim,
        key: format!("jakim_{zone}"),
        days,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_catalog_switches_on_january_first_2027() {
        assert_eq!(
            cache_catalog_for_date(NaiveDate::from_ymd_opt(2026, 12, 31).unwrap()),
            "legacy"
        );
        assert_eq!(
            cache_catalog_for_date(NaiveDate::from_ymd_opt(2027, 1, 1).unwrap()),
            "2027"
        );
    }

    #[test]
    fn cache_key_changes_for_selangor_zone_catalog() {
        let mut settings = AppSettings::default();
        settings.zone_code = "SGR02".to_string();
        let old_key = cache_key_for_date(&settings, NaiveDate::from_ymd_opt(2026, 12, 31).unwrap());
        let new_key = cache_key_for_date(&settings, NaiveDate::from_ymd_opt(2027, 1, 1).unwrap());
        assert_ne!(old_key, new_key);
    }

    #[test]
    fn cache_key_changes_for_sarawak_zone_catalog() {
        let mut settings = AppSettings::default();
        settings.zone_code = "SWK08".to_string();
        let old_key = cache_key_for_date(&settings, NaiveDate::from_ymd_opt(2026, 12, 31).unwrap());
        let new_key = cache_key_for_date(&settings, NaiveDate::from_ymd_opt(2027, 1, 1).unwrap());
        assert_ne!(old_key, new_key);
    }
}

#[derive(Debug, Deserialize)]
struct WaktuSolatV2Response {
    prayers: Vec<WaktuSolatV2Day>,
}

#[derive(Debug, Deserialize)]
struct WaktuSolatV2Day {
    day: u32,
    imsak: i64,
    fajr: i64,
    syuruk: i64,
    #[serde(default, rename = "dhuha")]
    _dhuha: Option<i64>,
    dhuhr: i64,
    asr: i64,
    maghrib: i64,
    isha: i64,
}

pub async fn migrate_2027_zone_for_date(settings: &mut AppSettings, date: NaiveDate) -> bool {
    if date < NaiveDate::from_ymd_opt(2027, 1, 1).unwrap()
        || !settings.country_code.eq_ignore_ascii_case("MY")
        || !(settings.zone_code.starts_with("SGR") || settings.zone_code.starts_with("SWK"))
    {
        return false;
    }

    let Ok(zone) = lookup_zone_for_coordinates(settings.latitude, settings.longitude).await else {
        return false;
    };
    let changed = settings.zone_code != zone.code;
    if changed {
        settings.zone_code = zone.code.to_string();
        settings.zone_name = format!("{} - {}", zone.state, zone.name);
    }
    changed
}

pub async fn migrate_selangor_zone(settings: &mut AppSettings) -> bool {
    migrate_2027_zone_for_date(settings, Local::now().date_naive()).await
}

async fn fetch_waktu_solat_month(
    zone: &str,
    year: i32,
    month: u32,
) -> Result<MonthlySchedule, String> {
    let client = reqwest::Client::builder()
        .timeout(StdDuration::from_secs(10))
        .build()
        .map_err(|e| e.to_string())?;
    let url = format!("https://api.waktusolat.app/v2/solat/{zone}?year={year}&month={month}");
    let resp = client
        .get(&url)
        .header("User-Agent", "SolatOverlay/0.1")
        .send()
        .await
        .map_err(|e| format!("Ralat rangkaian Waktu Solat API: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("Status Waktu Solat API HTTP {}", resp.status()));
    }
    let body: WaktuSolatV2Response = resp
        .json()
        .await
        .map_err(|e| format!("Ralat JSON Waktu Solat API: {e}"))?;
    parse_waktu_solat_v2_body(body, zone, year, month)
}

async fn fetch_jakim_via_waktu_solat_v1(
    zone: &str,
    year: i32,
    month: u32,
) -> Result<MonthlySchedule, String> {
    let client = reqwest::Client::builder()
        .timeout(StdDuration::from_secs(10))
        .build()
        .map_err(|e| e.to_string())?;
    let url = format!("https://api.waktusolat.app/solat/{zone}?year={year}&month={month}");
    let response = client
        .get(&url)
        .header("User-Agent", "SolatOverlay/0.1")
        .send()
        .await
        .map_err(|e| format!("Ralat rangkaian Waktu Solat API v1: {e}"))?;
    if !response.status().is_success() {
        return Err(format!(
            "Status Waktu Solat API v1 HTTP {}",
            response.status()
        ));
    }
    let body: JakimResponse = response
        .json()
        .await
        .map_err(|e| format!("Ralat JSON Waktu Solat API v1: {e}"))?;
    let raw_days = body.prayer_time.unwrap_or_default();
    let days = raw_days
        .into_iter()
        .filter_map(|day| {
            Some(PrayerDay {
                date: parse_jakim_date(&day.date)?,
                imsak: trim_hhmm(&day.imsak),
                subuh: trim_hhmm(&day.fajr),
                syuruk: trim_hhmm(&day.syuruk),
                zohor: trim_hhmm(&day.dhuhr),
                asar: trim_hhmm(&day.asr),
                maghrib: trim_hhmm(&day.maghrib),
                isyak: trim_hhmm(&day.isha),
            })
        })
        .collect::<Vec<_>>();
    if days.is_empty() {
        return Err("Waktu Solat API v1 tidak memulangkan jadual yang sah".to_string());
    }
    Ok(MonthlySchedule {
        year,
        month,
        source: DataSourceKind::WaktuSolat,
        key: format!("waktusolat_v1_{zone}"),
        days,
    })
}

fn parse_waktu_solat_v2_body(
    body: WaktuSolatV2Response,
    zone: &str,
    year: i32,
    month: u32,
) -> Result<MonthlySchedule, String> {
    let days = body
        .prayers
        .into_iter()
        .filter_map(|d| {
            let date = NaiveDate::from_ymd_opt(year, month, d.day)?;
            let to_hhmm = |timestamp| -> Option<String> {
                Some(
                    chrono::DateTime::from_timestamp(timestamp, 0)?
                        .with_timezone(&chrono::FixedOffset::east_opt(8 * 3600)?)
                        .format("%H:%M")
                        .to_string(),
                )
            };
            Some(PrayerDay {
                date: date.format("%Y-%m-%d").to_string(),
                imsak: to_hhmm(d.imsak)?,
                subuh: to_hhmm(d.fajr)?,
                syuruk: to_hhmm(d.syuruk)?,
                zohor: to_hhmm(d.dhuhr)?,
                asar: to_hhmm(d.asr)?,
                maghrib: to_hhmm(d.maghrib)?,
                isyak: to_hhmm(d.isha)?,
            })
        })
        .collect::<Vec<_>>();
    if days.is_empty() {
        return Err("Waktu Solat API tidak memulangkan jadual yang sah".to_string());
    }
    Ok(MonthlySchedule {
        year,
        month,
        source: DataSourceKind::WaktuSolat,
        key: format!("waktusolat_{zone}"),
        days,
    })
}

#[cfg(test)]
mod v2_tests {
    use super::*;

    #[test]
    fn parses_2027_v2_schedule_with_epoch_times() {
        let body: WaktuSolatV2Response = serde_json::from_str(
            r#"{"prayers":[{"day":1,"imsak":1798754160,"fajr":1798754760,"syuruk":1798759080,"dhuhr":1798780800,"asr":1798792920,"maghrib":1798802160,"isha":1798806660}]}"#,
        )
        .unwrap();
        let schedule = parse_waktu_solat_v2_body(body, "SGR01", 2027, 1).unwrap();
        assert_eq!(schedule.days[0].date, "2027-01-01");
        assert_eq!(schedule.days[0].subuh, "06:06");
        assert_eq!(schedule.days[0].zohor, "13:20");
    }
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
    let mut effective_settings = settings.clone();
    let mut note: Option<String> = None;
    if effective_settings.country_code.eq_ignore_ascii_case("MY")
        && (effective_settings.zone_code.starts_with("SGR")
            || effective_settings.zone_code.starts_with("SWK"))
    {
        migrate_selangor_zone(&mut effective_settings).await;
    }
    let settings = &effective_settings;
    let key = cache_key(settings);

    if !force_refresh {
        if let Some(cached) = load_cached_month(app, year, month, &key) {
            return (cached, None);
        }
    }

    let fetched = match settings.provider_mode {
        ProviderMode::WaktuSolat => {
            match fetch_waktu_solat_month(&settings.zone_code, year, month).await {
                Ok(schedule) => Ok(schedule),
                Err(v2_error) => {
                    match fetch_jakim_via_waktu_solat_v1(&settings.zone_code, year, month).await {
                        Ok(schedule) => Ok(schedule),
                        Err(v1_error) => Err(format!(
                            "Waktu Solat API v2 gagal ({v2_error}); v1 gagal ({v1_error})"
                        )),
                    }
                }
            }
        }
        ProviderMode::Offline => Ok(compute_offline_month(
            settings.latitude,
            settings.longitude,
            year,
            month,
        )),
        ProviderMode::Jakim => fetch_jakim_month(&settings.zone_code, year, month).await,
        ProviderMode::Aladhan => {
            fetch_aladhan_month(settings.latitude, settings.longitude, year, month).await
        }
        ProviderMode::Auto => {
            if settings.country_code.eq_ignore_ascii_case("MY") {
                match fetch_waktu_solat_month(&settings.zone_code, year, month).await {
                    Ok(s) => {
                        if note.is_some() {
                            note = None;
                        }
                        Ok(s)
                    }
                    Err(err_v2) => {
                        match fetch_jakim_via_waktu_solat_v1(&settings.zone_code, year, month).await
                        {
                            Ok(s) => {
                                note = Some(format!("Waktu Solat API v2 gagal ({err_v2}). Menggunakan endpoint v1 sebagai sandaran."));
                                Ok(s)
                            }
                            Err(err_v1) => {
                                match fetch_jakim_month(&settings.zone_code, year, month).await {
                                    Ok(s) => {
                                        note = Some(format!("Waktu Solat API gagal ({err_v2}; {err_v1}). Menggunakan JAKIM e-Solat sebagai sandaran."));
                                        Ok(s)
                                    }
                                    Err(err_jakim) => {
                                        note = Some(format!("Semua sumber Malaysia gagal ({err_v2}; {err_v1}; {err_jakim}). Menggunakan kiraan luar talian."));
                                        Err(err_jakim)
                                    }
                                }
                            }
                        }
                    }
                }
            } else {
                match fetch_aladhan_month(settings.latitude, settings.longitude, year, month).await
                {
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
