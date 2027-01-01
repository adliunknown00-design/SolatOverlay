import { invoke } from "@tauri-apps/api/core";
import { check } from "@tauri-apps/plugin-updater";
import { relaunch } from "@tauri-apps/plugin-process";
import {
  AppSettings,
  AppSnapshot,
  DataSourceKind,
  ZoneInfo,
  applyTheme,
  resolveLang,
} from "./types";

const STRINGS = {
  ms: {
    schedule: "Jadual",
    settings: "Tetapan",
    nextPrayer: "Waktu Seterusnya",
    refresh: "Segar Semula",
    testMasuk: "Uji Pop-up Masuk Waktu",
    testWarn: "Uji Amaran 15m",
    save: "Simpan Tetapan",
    saved: "Disimpan!",
    detect: "Kesan Auto",
    at: "pada",
    source: "Sumber Data",
    zone: "Zon Malaysia",
    monitor: "Monitor Overlay",
    audio: "Audio Masuk Waktu",
    lang: "Bahasa",
    theme: "Tema",
    masukSecs: "Tempoh Pop-up Masuk (saat, 0 = kekal)",
    warnSecs: "Tempoh Pop-up Amaran (saat)",
    chkWarnAudio: "Bunyi amaran 30 & 15 minit",
    chkEarlyMorning: "Amaran 30/15m sebelum Subuh (awal pagi)",
    chkDnd: "Hormati Focus Assist / Do Not Disturb",
    chkAutostart: "Mula automatik bersama Windows",
  },
  en: {
    schedule: "Schedule",
    settings: "Settings",
    nextPrayer: "Next Prayer",
    refresh: "Refresh",
    testMasuk: "Test Prayer Popup",
    testWarn: "Test 15m Warning",
    save: "Save Settings",
    saved: "Saved!",
    detect: "Auto Detect",
    at: "at",
    source: "Data Source",
    zone: "Malaysia Zone",
    monitor: "Overlay Monitor",
    audio: "Prayer Time Audio",
    lang: "Language",
    theme: "Theme",
    masukSecs: "Prayer Popup Duration (secs, 0 = stay)",
    warnSecs: "Warning Popup Duration (secs)",
    chkWarnAudio: "30 & 15 minute warning sound",
    chkEarlyMorning: "30/15m warnings before Fajr (early morning)",
    chkDnd: "Respect Focus Assist / Do Not Disturb",
    chkAutostart: "Start automatically with Windows",
  },
};

let currentSnapshot: AppSnapshot | null = null;
let zones: ZoneInfo[] = [];
let countdownTimer: number | null = null;
let availableUpdate: Awaited<ReturnType<typeof check>> = null;
let updateBusy = false;

function setUpdateStatus(message: string, isError = false) {
  const status = document.getElementById("update-status")!;
  status.textContent = message;
  status.classList.toggle("error-text", isError);
}

async function checkForUpdates(showError = true) {
  if (updateBusy) return;
  updateBusy = true;
  const checkButton = document.getElementById("btn-check-update") as HTMLButtonElement;
  checkButton.disabled = true;
  setUpdateStatus("Sedang menyemak kemas kini…");
  document.getElementById("btn-install-update")!.classList.add("hidden");
  document.getElementById("update-notes")!.classList.add("hidden");
  try {
    availableUpdate = await check({ timeout: 15000 });
    if (!availableUpdate) {
      setUpdateStatus("Aplikasi anda sudah versi terkini.");
      return;
    }
    setUpdateStatus(`Versi ${availableUpdate.version} tersedia.`);
    const notes = availableUpdate.body?.trim();
    if (notes) {
      const notesEl = document.getElementById("update-notes")!;
      notesEl.textContent = notes;
      notesEl.classList.remove("hidden");
    }
    document.getElementById("btn-install-update")!.classList.remove("hidden");
  } catch (error) {
    if (showError) {
      const details = String(error);
      const message = details.includes("__TAURI_UPDATER_PUBLIC_KEY__")
        ? "Updater belum diaktifkan: public key tandatangan belum dikonfigurasi."
        : `Gagal menyemak kemas kini: ${details}`;
      setUpdateStatus(message, true);
    } else {
      setUpdateStatus("Semakan kemas kini tidak berjaya. Cuba semula kemudian.", true);
    }
  } finally {
    updateBusy = false;
    checkButton.disabled = false;
  }
}

async function installAvailableUpdate() {
  if (!availableUpdate || updateBusy) return;
  updateBusy = true;
  const installButton = document.getElementById("btn-install-update") as HTMLButtonElement;
  installButton.disabled = true;
  setUpdateStatus("Memuat turun dan memasang kemas kini…");
  try {
    await availableUpdate.downloadAndInstall((event) => {
      if (event.event === "Started") {
        const size = event.data.contentLength;
        setUpdateStatus(size ? `Memuat turun kemas kini (0 / ${Math.ceil(size / 1024)} KB)…` : "Memuat turun kemas kini…");
      } else if (event.event === "Progress") {
        setUpdateStatus("Memuat turun kemas kini…");
      } else if (event.event === "Finished") {
        setUpdateStatus("Kemas kini dimuat turun. Aplikasi akan dimulakan semula…");
      }
    });
    await relaunch();
  } catch (error) {
    setUpdateStatus(`Kemas kini gagal: ${String(error)}`, true);
    installButton.disabled = false;
    updateBusy = false;
  }
}

function sourceLabel(src: DataSourceKind): string {
  if (src === "waktu_solat") return "Waktu Solat API";
  if (src === "jakim") return "Waktu Solat Malaysia";
  if (src === "aladhan") return "Aladhan API";
  return "Adhan Offline (20°/18°)";
}

function fmtCountdown(secs: number): string {
  const s = Math.max(0, secs);
  const h = Math.floor(s / 3600);
  const m = Math.floor((s % 3600) / 60);
  const sec = s % 60;
  return [h, m, sec].map((n) => String(n).padStart(2, "0")).join(":");
}

function applyTranslations(lang: "ms" | "en") {
  const t = STRINGS[lang];
  (document.getElementById("btn-tab-schedule") as HTMLButtonElement).textContent = t.schedule;
  (document.getElementById("btn-tab-settings") as HTMLButtonElement).textContent = t.settings;
  (document.getElementById("lbl-next") as HTMLElement).textContent = t.nextPrayer;
  (document.getElementById("btn-refresh") as HTMLButtonElement).textContent = t.refresh;
  (document.getElementById("btn-test-masuk") as HTMLButtonElement).textContent = t.testMasuk;
  (document.getElementById("btn-test-warn") as HTMLButtonElement).textContent = t.testWarn;
  (document.getElementById("btn-save") as HTMLButtonElement).textContent = t.save;
  (document.getElementById("btn-detect") as HTMLButtonElement).textContent = t.detect;
  (document.getElementById("lbl-provider") as HTMLElement).textContent = t.source;
  (document.getElementById("lbl-zone") as HTMLElement).textContent = t.zone;
  (document.getElementById("lbl-monitor") as HTMLElement).textContent = t.monitor;
  (document.getElementById("lbl-audio") as HTMLElement).textContent = t.audio;
  (document.getElementById("lbl-lang") as HTMLElement).textContent = t.lang;
  (document.getElementById("lbl-theme") as HTMLElement).textContent = t.theme;
  (document.getElementById("lbl-masuk-secs") as HTMLElement).textContent = t.masukSecs;
  (document.getElementById("lbl-warn-secs") as HTMLElement).textContent = t.warnSecs;
  (document.getElementById("lbl-chk-wa") as HTMLElement).textContent = t.chkWarnAudio;
  (document.getElementById("lbl-chk-em") as HTMLElement).textContent = t.chkEarlyMorning;
  (document.getElementById("lbl-chk-dnd") as HTMLElement).textContent = t.chkDnd;
  (document.getElementById("lbl-chk-auto") as HTMLElement).textContent = t.chkAutostart;
}

function renderSnapshot(snap: AppSnapshot) {
  currentSnapshot = snap;
  const lang = resolveLang(snap.settings.language);
  applyTheme(snap.settings.theme);
  applyTranslations(lang);

  const sub = document.getElementById("zone-subtitle")!;
  sub.textContent = `${snap.settings.zone_code} • ${snap.settings.zone_name}`;

  const muteBtn = document.getElementById("btn-mute")!;
  muteBtn.textContent = snap.settings.mute_all ? "🔇" : "🔊";

  document.getElementById("source-pill")!.textContent = sourceLabel(snap.active_source);

  const noteEl = document.getElementById("status-note")!;
  if (snap.status_note) {
    noteEl.textContent = snap.status_note;
    noteEl.classList.remove("hidden");
  } else {
    noteEl.classList.add("hidden");
  }

  const nextName = document.getElementById("next-name")!;
  const nextCd = document.getElementById("next-countdown")!;
  const nextAt = document.getElementById("next-at")!;

  if (snap.next_event) {
    nextName.textContent = snap.next_event.label;
    nextAt.textContent = `${STRINGS[lang].at} ${snap.next_event.target_time}`;
    let remaining = snap.next_event.seconds_remaining;
    nextCd.textContent = fmtCountdown(remaining);
    if (countdownTimer !== null) clearInterval(countdownTimer);
    countdownTimer = window.setInterval(() => {
      remaining -= 1;
      if (remaining <= 0) {
        loadSnapshot();
      } else {
        nextCd.textContent = fmtCountdown(remaining);
      }
    }, 1000);
  } else {
    nextName.textContent = "-";
    nextCd.textContent = "--:--:--";
    nextAt.textContent = "-";
  }

  const list = document.getElementById("prayer-list")!;
  list.innerHTML = "";
  if (snap.today) {
    const rows: [string, string][] = [
      ["Imsak", snap.today.imsak],
      ["Subuh", snap.today.subuh],
      ["Syuruk", snap.today.syuruk],
      ["Zohor", snap.today.zohor],
      ["Asar", snap.today.asar],
      ["Maghrib", snap.today.maghrib],
      ["Isyak", snap.today.isyak],
    ];
    const current = snap.next_event?.current_prayer ?? "";
    for (const [name, time] of rows) {
      const div = document.createElement("div");
      div.className = "prayer-row" + (name === current ? " active" : "");
      div.innerHTML = `<span class="pname">${name}</span><span class="ptime">${time}</span>`;
      list.appendChild(div);
    }
  }

  populateSettingsForm(snap.settings);
}

function populateSettingsForm(s: AppSettings) {
  (document.getElementById("sel-provider") as HTMLSelectElement).value = s.provider_mode;
  (document.getElementById("sel-zone") as HTMLSelectElement).value = s.zone_code;
  document.getElementById("inp-lat")!.textContent = s.latitude.toFixed(4);
  document.getElementById("inp-lon")!.textContent = s.longitude.toFixed(4);
  (document.getElementById("sel-monitor") as HTMLSelectElement).value = s.monitor_target;
  (document.getElementById("sel-audio") as HTMLSelectElement).value = s.masuk_audio;
  (document.getElementById("sel-lang") as HTMLSelectElement).value = s.language;
  (document.getElementById("sel-theme") as HTMLSelectElement).value = s.theme;
  (document.getElementById("inp-masuk-secs") as HTMLInputElement).value = String(
    s.masuk_auto_hide_secs,
  );
  (document.getElementById("inp-warn-secs") as HTMLInputElement).value = String(
    s.warning_duration_secs,
  );
  (document.getElementById("chk-warning-audio") as HTMLInputElement).checked =
    s.warning_audio_enabled;
  (document.getElementById("chk-early-morning") as HTMLInputElement).checked =
    s.early_morning_warnings;
  (document.getElementById("chk-dnd") as HTMLInputElement).checked = s.respect_dnd;
  (document.getElementById("chk-autostart") as HTMLInputElement).checked = s.auto_start;
}

async function loadSnapshot() {
  const snap = await invoke<AppSnapshot>("get_snapshot");
  renderSnapshot(snap);
}

async function init() {
  zones = await invoke<ZoneInfo[]>("list_jakim_zones");
  const selState = document.getElementById("sel-state") as HTMLSelectElement;
  const selZone = document.getElementById("sel-zone") as HTMLSelectElement;
  const states = [...new Set(zones.map((zone) => zone.state))];
  for (const state of states) {
    const opt = document.createElement("option");
    opt.value = state;
    opt.textContent = state;
    selState.appendChild(opt);
  }

  const populateZones = (preferredCode?: string) => {
    const stateZones = zones.filter((zone) => zone.state === selState.value);
    selZone.replaceChildren(...stateZones.map((z) => {
      const opt = document.createElement("option");
      opt.value = z.code;
      opt.textContent = `${z.code} — ${z.name}`;
      return opt;
    }));
    if (preferredCode && stateZones.some((zone) => zone.code === preferredCode)) {
      selZone.value = preferredCode;
    }
  };

  const setCoordinatesFromZone = () => {
    const chosen = zones.find((z) => z.code === selZone.value);
    if (chosen) {
      document.getElementById("inp-lat")!.textContent = chosen.lat.toFixed(4);
      document.getElementById("inp-lon")!.textContent = chosen.lon.toFixed(4);
    }
  };

  selState.addEventListener("change", () => {
    populateZones();
    setCoordinatesFromZone();
  });
  selZone.addEventListener("change", setCoordinatesFromZone);

  const detectZoneFromCoordinates = async (latitude: number, longitude: number) => {
    try {
      const detected = await invoke<ZoneInfo>("detect_zone_for_coordinates", { latitude, longitude });
      const detectedZone = zones.find((zone) => zone.code === detected.code);
      if (detectedZone) {
        selState.value = detectedZone.state;
        populateZones(detectedZone.code);
        document.getElementById("inp-lat")!.textContent = latitude.toFixed(4);
        document.getElementById("inp-lon")!.textContent = longitude.toFixed(4);
      }
    } catch {
      // Keep the backend's location selection if a zone lookup is unavailable.
    }
  };

  const tabSchedule = document.getElementById("btn-tab-schedule")!;
  const tabSettings = document.getElementById("btn-tab-settings")!;
  const viewSchedule = document.getElementById("view-schedule")!;
  const viewSettings = document.getElementById("view-settings")!;

  tabSchedule.addEventListener("click", () => {
    tabSchedule.classList.add("active");
    tabSettings.classList.remove("active");
    viewSchedule.classList.add("active");
    viewSettings.classList.remove("active");
  });

  tabSettings.addEventListener("click", () => {
    tabSettings.classList.add("active");
    tabSchedule.classList.remove("active");
    viewSettings.classList.add("active");
    viewSchedule.classList.remove("active");
  });

  document.getElementById("btn-mute")!.addEventListener("click", async () => {
    const muted = await invoke<boolean>("toggle_mute");
    if (currentSnapshot) {
      currentSnapshot.settings.mute_all = muted;
      document.getElementById("btn-mute")!.textContent = muted ? "🔇" : "🔊";
    }
  });

  document.getElementById("btn-refresh")!.addEventListener("click", async () => {
    const snap = await invoke<AppSnapshot>("refresh_now");
    renderSnapshot(snap);
  });

  document.getElementById("btn-detect")!.addEventListener("click", async () => {
    const snap = await invoke<AppSnapshot>("detect_location");
    renderSnapshot(snap);
    if (snap.settings.country_code.toUpperCase() === "MY")
      await detectZoneFromCoordinates(snap.settings.latitude, snap.settings.longitude);
  });

  document.getElementById("btn-test-masuk")!.addEventListener("click", async () => {
    await invoke("test_overlay", { kind: "masuk" });
  });

  document.getElementById("btn-test-warn")!.addEventListener("click", async () => {
    await invoke("test_overlay", { kind: "warning15" });
  });

  document.getElementById("settings-form")!.addEventListener("submit", async (e) => {
    e.preventDefault();
    if (!currentSnapshot) return;
    const zoneCode = (document.getElementById("sel-zone") as HTMLSelectElement).value;
    const zoneObj = zones.find((z) => z.code === zoneCode);
    const parsedMasuk = parseInt(
      (document.getElementById("inp-masuk-secs") as HTMLInputElement).value,
      10,
    );
    const parsedWarn = parseInt(
      (document.getElementById("inp-warn-secs") as HTMLInputElement).value,
      10,
    );
    const updated: AppSettings = {
      ...currentSnapshot.settings,
      provider_mode: (document.getElementById("sel-provider") as HTMLSelectElement)
        .value as AppSettings["provider_mode"],
      zone_code: zoneCode,
      zone_name: zoneObj ? `${zoneObj.state} - ${zoneObj.name}` : currentSnapshot.settings.zone_name,
      latitude: zoneObj && currentSnapshot.settings.country_code.toUpperCase() === "MY"
        ? zoneObj.lat
        : currentSnapshot.settings.latitude,
      longitude: zoneObj && currentSnapshot.settings.country_code.toUpperCase() === "MY"
        ? zoneObj.lon
        : currentSnapshot.settings.longitude,
      monitor_target: (document.getElementById("sel-monitor") as HTMLSelectElement)
        .value as AppSettings["monitor_target"],
      masuk_audio: (document.getElementById("sel-audio") as HTMLSelectElement)
        .value as AppSettings["masuk_audio"],
      language: (document.getElementById("sel-lang") as HTMLSelectElement)
        .value as AppSettings["language"],
      theme: (document.getElementById("sel-theme") as HTMLSelectElement)
        .value as AppSettings["theme"],
      masuk_auto_hide_secs: Number.isFinite(parsedMasuk) && parsedMasuk >= 0 ? parsedMasuk : 60,
      warning_duration_secs: Number.isFinite(parsedWarn) && parsedWarn >= 5 ? parsedWarn : 60,
      warning_audio_enabled: (document.getElementById("chk-warning-audio") as HTMLInputElement)
        .checked,
      early_morning_warnings: (document.getElementById("chk-early-morning") as HTMLInputElement)
        .checked,
      respect_dnd: (document.getElementById("chk-dnd") as HTMLInputElement).checked,
      auto_start: (document.getElementById("chk-autostart") as HTMLInputElement).checked,
    };
    const snap = await invoke<AppSnapshot>("update_settings", { newSettings: updated });
    renderSnapshot(snap);
    const saveBtn = document.getElementById("btn-save") as HTMLButtonElement;
    const lang = resolveLang(snap.settings.language);
    saveBtn.textContent = STRINGS[lang].saved;
    setTimeout(() => {
      saveBtn.textContent = STRINGS[lang].save;
    }, 1500);
  });

  document.getElementById("btn-check-update")!.addEventListener("click", () => {
    void checkForUpdates(true);
  });
  document.getElementById("btn-install-update")!.addEventListener("click", () => {
    void installAvailableUpdate();
  });

  await loadSnapshot();
  void checkForUpdates(false);
  if (currentSnapshot?.settings.country_code.toUpperCase() === "MY") {
    await detectZoneFromCoordinates(currentSnapshot.settings.latitude, currentSnapshot.settings.longitude);
  } else {
    const initialZone = zones.find((zone) => zone.code === currentSnapshot?.settings.zone_code);
    if (initialZone) {
      selState.value = initialZone.state;
      populateZones(initialZone.code);
      setCoordinatesFromZone();
    } else {
      populateZones();
    }
  }
}

init();
