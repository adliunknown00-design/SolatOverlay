# Solat Overlay

Aplikasi desktop Windows untuk waktu solat & peringatan tanpa mencuri fokus — dibina untuk gamers dan pengguna separuh masa.

[![Release](https://img.shields.io/github/v/release/adliunknown00-design/SolatOverlay?include_prereleases&label=latest%20release)](https://github.com/adliunknown00-design/SolatOverlay/releases)
[![License](https://img.shields.io/github/license/adliunknown00-design/SolatOverlay)](LICENSE)
[![Platform](https://img.shields.io/badge/platform-Windows-blue)](https://github.com/adliunknown00-design/SolatOverlay/releases)

---

## Ciri Utama

### Sumber Data Waktu Solat
- **JAKIM e-Solat** — rasmi untuk Malaysia (58 zon)
- **Aladhan API** — antarabangsa (koordinat lat/lon)
- **Adhan Offline** — pengiraan tempatan (Subuh 20° / Isyak 18°) sebagai *fallback*
- Cache bulanan disimpan secara tempatan — tiada rangkaian diperlukan selepas muat turun pertama

### Overlay Gaming-Safe
- **Borderless / Windowed:** Win32 `WS_EX_NOACTIVATE` + topmost overlay di penjuru kanan atas monitor aktif/utama
- **Exclusive Fullscreen:** Sandaran Windows Toast (muncul di Action Center)
- **Tiada DirectX/Vulkan hooks** — selamat untuk anti-cheat (Vanguard, EAC, VAC, BattlEye)
- **Lewati Focus Assist / Do Not Disturb** secara lalai (boleh ditukar di tetapan)

### Peringatan Waktu
| Jenis | Waktu | Bunyi | Auto-tutup (lalai) |
|-------|-------|-------|-------------------|
| **Masuk Waktu** | 5 waktu fardhu | Adhan pendek | 60 saat (0 = kekal) |
| **Amaran 30m** | Sebelum waktu tamat | Ringkas | 60 saat |
| **Amaran 15m** | Sebelum waktu tamat | Ringkas | 60 saat |
| **Syuruk** | Tamat Subuh | Ringkas | 60 saat |
| **Subuh (awal pagi)** | Tamat Isyak | Ringkas | 60 saat (boleh dimatikan) |

### Tetapan Lengkap
- **Bahasa:** Bahasa Melayu / English (auto mengikut sistem)
- **Tema:** Gelap (lalai) / Cerah / Sistem
- **Monitor overlay:** Utama / Monitor aktif / Nomor monitor tertentu
- **Audio masuk waktu:** Adhan pendek / Adhan penuh / Senyap
- **Mula automatik bersama Windows** (tray-first)

---

## Pemasangan

### Muat Turun Terkini
👉 **[Halaman Release GitHub](https://github.com/adliunknown00-design/SolatOverlay/releases)**

Dua pemasang disediakan:
| Fail | Saiz | Keterangan |
|------|------|------------|
| `Solat-Overlay_<version>_x64-setup.exe` | ~3.1 MB | NSIS Installer (disyorkan) |
| `Solat-Overlay_<version>_x64_en-US.msi` | ~4.6 MB | MSI Installer (untuk deployment enterprise) |

### Keperluan Sistem
- Windows 10 1809+ / Windows 11 (64-bit)
- [WebView2 Runtime](https://developer.microsoft.com/en-us/microsoft-edge/webview2/) (biasanya sudah terpasang)
- Tidak memerlukan .NET Framework

---

## Membina dari Sumber

### Prasyarat
- Node.js ≥ 20 (`npm`/`npx`)
- Rust toolchain MSVC: `rustup default stable-x86_64-pc-windows-msvc`
- Visual Studio 2022 Build Tools dengan workload **Desktop development with C++**
- WebView2 Runtime

### Langkah
```bash
# 1. Klon repositori
git clone https://github.com/adliunknown00-design/SolatOverlay.git
cd SolatOverlay

# 2. Pasang kebergantungan frontend
npm install

# 3. Bina & jalankan (dev mode)
npm run tauri dev

# 4. Bina untuk pengeluaran
npm run tauri build
```
Artefak hasil binaan berada di `src-tauri/target/release/bundle/`.

---

## Senibina Ringkas

```
src/                    # Frontend (TypeScript + Vite)
├── main.ts             # Logik utama UI (tray window)
├── overlay.ts          # Logik overlay popup
├── styles.css          # Tema gelap/cerah & responsif
├── types.ts            # Taip TypeScript & utiliti
├── index.html          # UI tetapan & jadual
└── overlay.html        # Template overlay popup

src-tauri/              # Backend (Rust)
├── src/
│   ├── main.rs         # Titik masuk, tray, auto-start
│   ├── lib.rs          # Perintah Tauri & pengendali window
│   ├── models.rs       # Struct data & serialisasi
│   ├── zones.rs        # 58 zon JAKIM e-Solat
│   ├── storage.rs      # Penyimpanan settings.json + cache
│   ├── providers.rs    # JAKIM / Aladhan / Adhan offline
│   ├── scheduler.rs    # Penjadualan peringatan & overlay
│   └── overlay.rs      # Win32 overlay (ShowWindow, SW_HIDE)
├── Cargo.toml
├── tauri.conf.json
├── build.rs
└── icons/              # Ikon aplikasi (PNG/ICO)
```

---

## Lesen

**MIT License** — lihat [LICENSE](LICENSE).

---

## Sumbangan

Pull request diterima. Sila buka *issue* dahulu untuk perubahan besar.

---

## Ucapan Terima Kasih

- [JAKIM e-Solat](https://www.e-solat.gov.my/) — data waktu solat rasmi Malaysia
- [Aladhan API](https://aladhan.com/prayer-times-api) — API waktu solat antarabangsa
- [adhan](https://github.com/batoulapps/adhan-rs) — pengiraan waktu solat offline (Rust)
- [Tauri](https://tauri.app/) — kerangka aplikasi desktop ringan & selamat

---

## English Version

# Solat Overlay

A Windows desktop app for prayer times & notifications that **never steals focus** — built for gamers and power users.

### Key Features

**Prayer Time Sources**
- **JAKIM e-Solat** — official for Malaysia (58 zones)
- **Aladhan API** — worldwide (lat/lon coordinates)
- **Adhan Offline** — local calculation (Fajr 20° / Isha 18°) as fallback
- Monthly local cache — no network needed after first download

**Gaming-Safe Overlay**
- **Borderless / Windowed:** Win32 `WS_EX_NOACTIVATE` + topmost overlay at top-right of active/primary monitor
- **Exclusive Fullscreen:** Windows Toast fallback (appears in Action Center)
- **No DirectX/Vulkan hooks** — safe for anti-cheat (Vanguard, EAC, VAC, BattlEye)
- **Bypasses Focus Assist / Do Not Disturb** by default (configurable)

**Notifications**
| Type | Trigger | Sound | Auto-dismiss (default) |
|------|---------|-------|------------------------|
| **Prayer Entry** | 5 fard prayers | Short Adhan | 60s (0 = stay) |
| **30m Warning** | Before prayer ends | Brief | 60s |
| **15m Warning** | Before prayer ends | Brief | 60s |
| **Syuruk** | Fajr end | Brief | 60s |
| **Fajr (early AM)** | Isha end | Brief | 60s (can disable) |

**Full Settings**
- Language: Malay / English (auto from system)
- Theme: Dark (default) / Light / System
- Overlay monitor: Primary / Active / Specific monitor number
- Prayer entry audio: Short Adhan / Full Adhan / Silent
- Auto-start with Windows (tray-first)

### Installation

**Latest Download** → [GitHub Releases](https://github.com/adliunknown00-design/SolatOverlay/releases)

Two installers provided:
| File | Size | Notes |
|------|------|-------|
| `Solat-Overlay_<version>_x64-setup.exe` | ~3.1 MB | NSIS Installer (recommended) |
| `Solat-Overlay_<version>_x64_en-US.msi` | ~4.6 MB | MSI Installer (enterprise deployment) |

### System Requirements
- Windows 10 1809+ / Windows 11 (64-bit)
- [WebView2 Runtime](https://developer.microsoft.com/en-us/microsoft-edge/webview2/) (usually pre-installed)
- No .NET Framework required

### Building from Source

**Prerequisites**
- Node.js ≥ 20
- Rust MSVC toolchain: `rustup default stable-x86_64-pc-windows-msvc`
- Visual Studio 2022 Build Tools with **Desktop development with C++** workload
- WebView2 Runtime

**Steps**
```bash
git clone https://github.com/adliunknown00-design/SolatOverlay.git
cd SolatOverlay
npm install
npm run tauri dev      # development
npm run tauri build    # production bundles
```
Artifacts in `src-tauri/target/release/bundle/`.

### License
MIT — see [LICENSE](LICENSE).

### Acknowledgements
- [JAKIM e-Solat](https://www.e-solat.gov.my/) — official Malaysia prayer times
- [Aladhan API](https://aladhan.com/prayer-times-api) — worldwide prayer times API
- [adhan-rs](https://github.com/batoulapps/adhan-rs) — offline prayer calculation (Rust)
- [Tauri](https://tauri.app/) — lightweight, secure desktop framework

## Screenshots

![SolatOverlay app](apps.png)

![SolatOverlay settings](settings.png)

![Notification 15 minit terakhir](notification-15-minit-terakhir.png)

![Notification masuk waktu](notification-masuk-waktu.png)
