use crate::models::ZoneInfo;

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

pub fn nearest_jakim_zone(lat: f64, lon: f64) -> &'static ZoneInfo {
    JAKIM_ZONES
        .iter()
        .min_by(|a, b| {
            let da = (a.lat - lat).powi(2) + (a.lon - lon).powi(2);
            let db = (b.lat - lat).powi(2) + (b.lon - lon).powi(2);
            da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
        })
        .unwrap_or(&JAKIM_ZONES[57])
}
