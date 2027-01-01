use crate::models::ZoneInfo;
use chrono::{Local, NaiveDate};

pub const JAKIM_ZONES: &[ZoneInfo] = &[
    ZoneInfo { code: "JHR01", state: "Johor", name: "Pulau Aur dan Pulau Pemanggil", lat: 2.448, lon: 104.525 },
    ZoneInfo { code: "JHR02", state: "Johor", name: "Johor Bahru, Kota Tinggi, Mersing, Kulai", lat: 1.4927, lon: 103.7414 },
    ZoneInfo { code: "JHR03", state: "Johor", name: "Kluang, Pontian", lat: 2.0301, lon: 103.3185 },
    ZoneInfo { code: "JHR04", state: "Johor", name: "Batu Pahat, Muar, Segamat, Gemas Johor, Tangkak", lat: 1.8548, lon: 102.9325 },
    ZoneInfo { code: "KDH01", state: "Kedah", name: "Kota Setar, Kubang Pasu, Pokok Sena", lat: 6.1248, lon: 100.3678 },
    ZoneInfo { code: "KDH02", state: "Kedah", name: "Kuala Muda, Yan, Pendang", lat: 5.647, lon: 100.4877 },
    ZoneInfo { code: "KDH03", state: "Kedah", name: "Padang Terap, Sik", lat: 6.261, lon: 100.616 },
    ZoneInfo { code: "KDH04", state: "Kedah", name: "Baling", lat: 5.676, lon: 100.917 },
    ZoneInfo { code: "KDH05", state: "Kedah", name: "Bandar Baharu, Kulim", lat: 5.365, lon: 100.561 },
    ZoneInfo { code: "KDH06", state: "Kedah", name: "Langkawi", lat: 6.35, lon: 99.8 },
    ZoneInfo { code: "KDH07", state: "Kedah", name: "Puncak Gunung Jerai", lat: 5.787, lon: 100.434 },
    ZoneInfo { code: "KTN01", state: "Kelantan", name: "Bachok, Kota Bharu, Machang, Pasir Mas, Pasir Puteh, Tanah Merah, Tumpat, Kuala Krai", lat: 6.1254, lon: 102.2381 },
    ZoneInfo { code: "KTN02", state: "Kelantan", name: "Gua Musang, Jeli, Lojing", lat: 4.8843, lon: 101.9644 },
    ZoneInfo { code: "MLK01", state: "Melaka", name: "Seluruh Negeri Melaka", lat: 2.1896, lon: 102.2501 },
    ZoneInfo { code: "NGS01", state: "Negeri Sembilan", name: "Tampin, Jempol", lat: 2.4701, lon: 102.2302 },
    ZoneInfo { code: "NGS02", state: "Negeri Sembilan", name: "Jelebu, Kuala Pilah, Rembau", lat: 2.7389, lon: 102.2487 },
    ZoneInfo { code: "NGS03", state: "Negeri Sembilan", name: "Port Dickson, Seremban", lat: 2.7258, lon: 101.9424 },
    ZoneInfo { code: "PHG01", state: "Pahang", name: "Pulau Tioman", lat: 2.7902, lon: 104.1698 },
    ZoneInfo { code: "PHG02", state: "Pahang", name: "Kuantan, Pekan, Rompin, Muadzam Shah", lat: 3.8077, lon: 103.326 },
    ZoneInfo { code: "PHG03", state: "Pahang", name: "Jerantut, Temerloh, Maran, Bera, Chenor, Jengka", lat: 3.4506, lon: 102.4176 },
    ZoneInfo { code: "PHG04", state: "Pahang", name: "Bentong, Lipis, Raub", lat: 3.5223, lon: 101.9087 },
    ZoneInfo { code: "PHG05", state: "Pahang", name: "Genting Sempah, Janda Baik, Bukit Tinggi", lat: 3.3504, lon: 101.8558 },
    ZoneInfo { code: "PHG06", state: "Pahang", name: "Cameron Highlands, Genting Higlands, Bukit Fraser", lat: 4.4721, lon: 101.3801 },
    ZoneInfo { code: "PLS01", state: "Perlis", name: "Kangar, Padang Besar, Arau", lat: 6.4414, lon: 100.1986 },
    ZoneInfo { code: "PNG01", state: "Pulau Pinang", name: "Seluruh Negeri Pulau Pinang", lat: 5.4164, lon: 100.3327 },
    ZoneInfo { code: "PRK01", state: "Perak", name: "Tapah, Slim River, Tanjung Malim", lat: 4.1973, lon: 101.2616 },
    ZoneInfo { code: "PRK02", state: "Perak", name: "Kuala Kangsar, Sg. Siput, Ipoh, Batu Gajah, Kampar", lat: 4.5975, lon: 101.0901 },
    ZoneInfo { code: "PRK03", state: "Perak", name: "Lenggong, Pengkalan Hulu, Grik", lat: 5.4326, lon: 101.1322 },
    ZoneInfo { code: "PRK04", state: "Perak", name: "Temengor, Belum", lat: 5.565, lon: 101.345 },
    ZoneInfo { code: "PRK05", state: "Perak", name: "Kg Gajah, Teluk Intan, Bagan Datuk, Seri Iskandar, Beruas, Parit, Lumut, Sitiawan, Pulau Pangkor", lat: 4.0259, lon: 101.0213 },
    ZoneInfo { code: "PRK06", state: "Perak", name: "Selama, Taiping, Bagan Serai, Parit Buntar", lat: 4.8519, lon: 100.7416 },
    ZoneInfo { code: "PRK07", state: "Perak", name: "Bukit Larut", lat: 4.863, lon: 100.793 },
    ZoneInfo { code: "SBH01", state: "Sabah", name: "Bahagian Sandakan (Timur), Bukit Garam, Semawang, Temanggong, Tambisan", lat: 5.8402, lon: 118.1179 },
    ZoneInfo { code: "SBH02", state: "Sabah", name: "Beluran, Telupid, Pinangah, Terusan, Kuamut, Bahagian Sandakan (Barat)", lat: 5.642, lon: 117.133 },
    ZoneInfo { code: "SBH03", state: "Sabah", name: "Lahad Datu, Silabukan, Kunak, Sahabat, Semporna, Tungku, Bahagian Tawau (Timur)", lat: 5.0268, lon: 118.327 },
    ZoneInfo { code: "SBH04", state: "Sabah", name: "Bandar Tawau, Balong, Merotai, Kalabakan, Bahagian Tawau (Barat)", lat: 4.2448, lon: 117.8912 },
    ZoneInfo { code: "SBH05", state: "Sabah", name: "Kudat, Kota Marudu, Pitas, Pulau Banggi, Bahagian Kudat", lat: 6.8831, lon: 116.8466 },
    ZoneInfo { code: "SBH06", state: "Sabah", name: "Gunung Kinabalu", lat: 6.075, lon: 116.558 },
    ZoneInfo { code: "SBH07", state: "Sabah", name: "Kota Kinabalu, Ranau, Kota Belud, Tuaran, Penampang, Papar, Putatan, Bahagian Pantai Barat", lat: 5.9804, lon: 116.0735 },
    ZoneInfo { code: "SBH08", state: "Sabah", name: "Pensiangan, Keningau, Tambunan, Nabawan, Bahagian Pendalaman (Atas)", lat: 5.3378, lon: 116.1602 },
    ZoneInfo { code: "SBH09", state: "Sabah", name: "Beaufort, Kuala Penyu, Sipitang, Tenom, Long Pasia, Membakut, Weston, Bahagian Pendalaman (Bawah)", lat: 5.3473, lon: 115.7455 },
    ZoneInfo { code: "SGR01", state: "Selangor", name: "Gombak, Petaling, Sepang, Hulu Langat, Hulu Selangor, S.Alam", lat: 3.0738, lon: 101.5183 },
    ZoneInfo { code: "SGR02", state: "Selangor", name: "Kuala Selangor, Sabak Bernam", lat: 3.35, lon: 101.25 },
    ZoneInfo { code: "SGR03", state: "Selangor", name: "Klang, Kuala Langat", lat: 3.0449, lon: 101.4456 },
    ZoneInfo { code: "SWK01", state: "Sarawak", name: "Limbang, Lawas, Sundar, Trusan", lat: 4.7501, lon: 115.0001 },
    ZoneInfo { code: "SWK02", state: "Sarawak", name: "Miri, Niah, Bekenu, Sibuti, Marudi", lat: 4.3995, lon: 113.9914 },
    ZoneInfo { code: "SWK03", state: "Sarawak", name: "Pandan, Belaga, Suai, Tatau, Sebauh, Bintulu", lat: 3.1667, lon: 113.0333 },
    ZoneInfo { code: "SWK04", state: "Sarawak", name: "Sibu, Mukah, Dalat, Song, Igan, Oya, Balingian, Kanowit, Kapit", lat: 2.2873, lon: 111.8305 },
    ZoneInfo { code: "SWK05", state: "Sarawak", name: "Sarikei, Matu, Julau, Rajang, Daro, Bintangor, Belawai", lat: 2.1286, lon: 111.5228 },
    ZoneInfo { code: "SWK06", state: "Sarawak", name: "Lubok Antu, Sri Aman, Roban, Debak, Kabong, Lingga, Engkelili, Betong, Spaoh, Pusa, Saratok", lat: 1.2371, lon: 111.4622 },
    ZoneInfo { code: "SWK07", state: "Sarawak", name: "Serian, Simunjan, Samarahan, Sebuyau, Meludam", lat: 1.167, lon: 110.567 },
    ZoneInfo { code: "SWK08", state: "Sarawak", name: "Kuching, Bau, Lundu, Sematan", lat: 1.5533, lon: 110.3592 },
    ZoneInfo { code: "SWK09", state: "Sarawak", name: "Zon Khas (Kampung Patarikan)", lat: 1.66, lon: 110.45 },
    ZoneInfo { code: "TRG01", state: "Terengganu", name: "Kuala Terengganu, Marang, Kuala Nerus", lat: 5.3117, lon: 103.1324 },
    ZoneInfo { code: "TRG02", state: "Terengganu", name: "Besut, Setiu", lat: 5.8333, lon: 102.5667 },
    ZoneInfo { code: "TRG03", state: "Terengganu", name: "Hulu Terengganu", lat: 5.0667, lon: 103.0167 },
    ZoneInfo { code: "TRG04", state: "Terengganu", name: "Dungun, Kemaman", lat: 4.75, lon: 103.4167 },
    ZoneInfo { code: "WLY01", state: "Wilayah Persekutuan", name: "Kuala Lumpur, Putrajaya", lat: 3.139, lon: 101.6869 },
    ZoneInfo { code: "WLY02", state: "Wilayah Persekutuan", name: "Labuan", lat: 5.2831, lon: 115.2308 },
];

// JAKIM's revised Selangor district zones take effect on 1 January 2027.
// Keep all other states unchanged; these coordinates are district-center
// representatives used for the offline calculation fallback and IP estimate.
const SELANGOR_ZONES_2027: &[ZoneInfo] = &[
    ZoneInfo {
        code: "SGR01",
        state: "Selangor",
        name: "Hulu Selangor",
        lat: 3.5667,
        lon: 101.6667,
    },
    ZoneInfo {
        code: "SGR02",
        state: "Selangor",
        name: "Gombak",
        lat: 3.4500,
        lon: 101.5500,
    },
    ZoneInfo {
        code: "SGR03",
        state: "Selangor",
        name: "Petaling",
        lat: 3.0738,
        lon: 101.5183,
    },
    ZoneInfo {
        code: "SGR04",
        state: "Selangor",
        name: "Hulu Langat",
        lat: 3.0000,
        lon: 101.8500,
    },
    ZoneInfo {
        code: "SGR05",
        state: "Selangor",
        name: "Sepang",
        lat: 2.7000,
        lon: 101.7500,
    },
    ZoneInfo {
        code: "SGR06",
        state: "Selangor",
        name: "Sabak Bernam",
        lat: 3.7690,
        lon: 100.9870,
    },
    ZoneInfo {
        code: "SGR07",
        state: "Selangor",
        name: "Kuala Selangor",
        lat: 3.3370,
        lon: 101.2500,
    },
    ZoneInfo {
        code: "SGR08",
        state: "Selangor",
        name: "Klang",
        lat: 3.0449,
        lon: 101.4456,
    },
    ZoneInfo {
        code: "SGR09",
        state: "Selangor",
        name: "Kuala Langat",
        lat: 2.8110,
        lon: 101.5000,
    },
];

// JAKIM's revised Sarawak zones take effect on 1 January 2027.
// Representative coordinates are used only for offline fallback and as a
// backup when the API's coordinate-to-zone lookup is unavailable.
const SARAWAK_ZONES_2027: &[ZoneInfo] = &[
    ZoneInfo { code: "SWK01", state: "Sarawak", name: "Bario, Ba'kelalan", lat: 3.7350, lon: 115.4780 },
    ZoneInfo { code: "SWK02", state: "Sarawak", name: "Merapok", lat: 4.9850, lon: 115.6200 },
    ZoneInfo { code: "SWK03", state: "Sarawak", name: "Lawas, Sundar, Trusan, Limbang, Nanga Mendamit", lat: 4.7501, lon: 115.0001 },
    ZoneInfo { code: "SWK04", state: "Sarawak", name: "Sungai Asap, Long Murum, Long Busang, Belaga", lat: 2.7500, lon: 113.7800 },
    ZoneInfo { code: "SWK05", state: "Sarawak", name: "Miri, Bekenu, Sibuti, Marudi, Mulu, Subis, Beluru, Tinjar, Telang Usan, Long Lama, Long Bedian, Niah, Suai", lat: 4.3995, lon: 113.9914 },
    ZoneInfo { code: "SWK06", state: "Sarawak", name: "Sebauh, Pandan, Bintulu, Tatau", lat: 3.1667, lon: 113.0333 },
    ZoneInfo { code: "SWK07", state: "Sarawak", name: "Bukit Mabong, Nanga Merit, Kapit, Song", lat: 2.0167, lon: 112.9333 },
    ZoneInfo { code: "SWK08", state: "Sarawak", name: "Balingian, Mukah, Oya, Dalat, Igan, Selangau, Kanowit, Sibu", lat: 2.2873, lon: 111.8305 },
    ZoneInfo { code: "SWK09", state: "Sarawak", name: "Matu, Daro, Julau, Bintangor, Pakan, Meradong, Sarikei, Tanjung Manis, Belawai, Rajang", lat: 2.1286, lon: 111.5228 },
    ZoneInfo { code: "SWK10", state: "Sarawak", name: "Kabong, Roban, Saratok, Nanga Budu, Pusa, Debak, Spaoh, Betong, Lubok Antu, Engkilili, Sri Aman, Lingga, Pantu", lat: 1.2371, lon: 111.4622 },
    ZoneInfo { code: "SWK11", state: "Sarawak", name: "Maludam, Sebuyau, Simunjan, Gedong, Tebedu, Balai Ringin, Serian, Sadong Jaya, Asajaya, Samarahan", lat: 1.4600, lon: 110.4900 },
    ZoneInfo { code: "SWK12", state: "Sarawak", name: "Siburan, Padawan, Bau, Kuching, Lundu, Sematan", lat: 1.5533, lon: 110.3592 },
];

pub fn jakim_zones_for_date(date: NaiveDate) -> Vec<ZoneInfo> {
    let use_2027_zones = date >= NaiveDate::from_ymd_opt(2027, 1, 1).unwrap();
    let mut zones = JAKIM_ZONES
        .iter()
        .filter(|zone| !use_2027_zones || (zone.state != "Selangor" && zone.state != "Sarawak"))
        .cloned()
        .collect::<Vec<_>>();
    if use_2027_zones {
        zones.extend_from_slice(SELANGOR_ZONES_2027);
        zones.extend_from_slice(SARAWAK_ZONES_2027);
    }
    zones
}

pub fn active_jakim_zones() -> Vec<ZoneInfo> {
    jakim_zones_for_date(Local::now().date_naive())
}

pub fn nearest_jakim_zone_for_date(lat: f64, lon: f64, date: NaiveDate) -> ZoneInfo {
    let change_date = NaiveDate::from_ymd_opt(2027, 1, 1).unwrap();
    if date >= change_date {
        // First determine whether the point belongs to Selangor at all using
        // the old JAKIM zone representatives. This keeps Kuala Lumpur,
        // Putrajaya, Negeri Sembilan and Pahang out of Selangor's broad bbox.
        let latitude_in_selangor = (2.70..=3.75).contains(&lat);
        let longitude_in_selangor = (101.15..=101.85).contains(&lon);
        let near_legacy_selangor = nearest_zone_in(lat, lon, JAKIM_ZONES).state == "Selangor";
        if latitude_in_selangor && longitude_in_selangor && near_legacy_selangor {
            let code = if lat >= 3.55 && lon >= 101.6 {
                "SGR01"
            } else if lat >= 3.75 && lon < 101.75 {
                "SGR06"
            } else if lat >= 3.2 && lon < 101.3 {
                "SGR07"
            } else if lat >= 2.95 && lon <= 101.45 && lon >= 101.3 {
                "SGR08"
            } else if lon >= 101.7 && lat >= 2.9 {
                "SGR04"
            } else if lon >= 101.55 && lat < 3.15 {
                "SGR05"
            } else if lat < 2.9 && lon < 101.7 {
                "SGR09"
            } else if lat >= 3.2 {
                "SGR02"
            } else {
                "SGR03"
            };
            return SELANGOR_ZONES_2027
                .iter()
                .find(|zone| zone.code == code)
                .unwrap()
                .clone();
        }
    }

    let zones = jakim_zones_for_date(date);
    nearest_zone_in(lat, lon, &zones)
}

fn nearest_zone_in(lat: f64, lon: f64, zones: &[ZoneInfo]) -> ZoneInfo {
    zones
        .iter()
        .min_by(|a, b| {
            let da = (a.lat - lat).powi(2) + (a.lon - lon).powi(2);
            let db = (b.lat - lat).powi(2) + (b.lon - lon).powi(2);
            da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
        })
        .cloned()
        .unwrap_or_else(|| JAKIM_ZONES[57].clone())
}

pub fn nearest_jakim_zone(lat: f64, lon: f64) -> ZoneInfo {
    nearest_jakim_zone_for_date(lat, lon, Local::now().date_naive())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selangor_has_three_zones_before_2027_and_nine_from_2027() {
        let before = jakim_zones_for_date(NaiveDate::from_ymd_opt(2026, 12, 31).unwrap());
        let after = jakim_zones_for_date(NaiveDate::from_ymd_opt(2027, 1, 1).unwrap());
        assert_eq!(
            before
                .iter()
                .filter(|zone| zone.state == "Selangor")
                .count(),
            3
        );
        assert_eq!(
            after.iter().filter(|zone| zone.state == "Selangor").count(),
            9
        );
        assert!(after
            .iter()
            .any(|zone| zone.code == "SGR09" && zone.name == "Kuala Langat"));
    }

    #[test]
    fn nearest_zone_uses_2027_selangor_district_codes() {
        let zone =
            nearest_jakim_zone_for_date(3.45, 101.55, NaiveDate::from_ymd_opt(2027, 1, 1).unwrap());
        assert_eq!(zone.code, "SGR02");
        assert_eq!(zone.name, "Gombak");
    }

    #[test]
    fn selangor_detection_covers_nine_districts() {
        let date = NaiveDate::from_ymd_opt(2027, 1, 1).unwrap();
        let cases = [
            (3.6, 101.6, "SGR01"),
            (3.45, 101.55, "SGR02"),
            (3.07, 101.52, "SGR03"),
            (3.0, 101.85, "SGR04"),
            (2.7, 101.75, "SGR05"),
            (3.77, 100.99, "SGR06"),
            (3.34, 101.25, "SGR07"),
            (3.05, 101.4, "SGR08"),
            (2.81, 101.5, "SGR09"),
        ];
        for (lat, lon, expected) in cases {
            assert_eq!(nearest_jakim_zone_for_date(lat, lon, date).code, expected);
        }
    }

    #[test]
    fn sarawak_has_nine_zones_before_2027_and_twelve_from_2027() {
        let before = jakim_zones_for_date(NaiveDate::from_ymd_opt(2026, 12, 31).unwrap());
        let after = jakim_zones_for_date(NaiveDate::from_ymd_opt(2027, 1, 1).unwrap());
        assert_eq!(
            before.iter().filter(|zone| zone.state == "Sarawak").count(),
            9
        );
        assert_eq!(
            after.iter().filter(|zone| zone.state == "Sarawak").count(),
            12
        );
        assert!(after
            .iter()
            .any(|zone| zone.code == "SWK12" && zone.name.contains("Kuching")));
    }

    #[test]
    fn selangor_update_does_not_capture_neighbouring_states() {
        let date = NaiveDate::from_ymd_opt(2027, 1, 1).unwrap();
        assert_eq!(
            nearest_jakim_zone_for_date(3.139, 101.6869, date).code,
            "WLY01"
        );
        assert_eq!(
            nearest_jakim_zone_for_date(2.7258, 101.9424, date).code,
            "NGS03"
        );
        assert_eq!(
            nearest_jakim_zone_for_date(3.8077, 103.326, date).code,
            "PHG02"
        );
    }
}
