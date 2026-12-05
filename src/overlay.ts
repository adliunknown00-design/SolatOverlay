import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { OverlayAlertPayload, applyTheme, resolveLang } from "./types";

let hideTimer: number | null = null;
let audioCtx: AudioContext | null = null;

function stopAudio() {
  if (audioCtx) {
    audioCtx.close().catch(() => {});
    audioCtx = null;
  }
}

function playTone(kind: OverlayAlertPayload["kind"], mode: OverlayAlertPayload["audio_mode"]) {
  stopAudio();
  if (mode === "silent") return;

  try {
    const ctx = new AudioContext();
    audioCtx = ctx;
    const now = ctx.currentTime;

    const notes =
      kind === "masuk_waktu"
        ? mode === "soft_chime"
          ? [523.25, 659.25, 783.99]
          : [440, 523.25, 659.25, 587.33, 523.25]
        : [587.33, 783.99];

    notes.forEach((freq, idx) => {
      const osc = ctx.createOscillator();
      const gain = ctx.createGain();
      osc.type = "sine";
      osc.frequency.setValueAtTime(freq, now + idx * 0.24);
      gain.gain.setValueAtTime(0.001, now + idx * 0.24);
      gain.gain.exponentialRampToValueAtTime(0.14, now + idx * 0.24 + 0.04);
      gain.gain.exponentialRampToValueAtTime(0.001, now + idx * 0.24 + 0.35);
      osc.connect(gain);
      gain.connect(ctx.destination);
      osc.start(now + idx * 0.24);
      osc.stop(now + idx * 0.24 + 0.38);
    });
  } catch {
    // Abaikan jika audio disekat
  }
}

async function dismiss() {
  if (hideTimer !== null) {
    clearTimeout(hideTimer);
    hideTimer = null;
  }
  stopAudio();
  try {
    await invoke("dismiss_overlay");
  } catch {
    // Sandaran jika command IPC gagal
    try {
      const { getCurrentWindow } = await import("@tauri-apps/api/window");
      await getCurrentWindow().hide();
    } catch {
      // Abaikan
    }
  }
}

function renderAlert(payload: OverlayAlertPayload) {
  applyTheme(payload.theme);
  const lang = resolveLang(payload.language);

  const card = document.getElementById("overlay-card")!;
  const badge = document.getElementById("ov-badge")!;
  const timeEl = document.getElementById("ov-time")!;
  const titleEl = document.getElementById("ov-title")!;
  const subEl = document.getElementById("ov-subtitle")!;

  const isWarn = payload.kind !== "masuk_waktu";
  card.classList.toggle("warning", isWarn);
  card.classList.toggle("masuk", !isWarn);

  badge.textContent = isWarn
    ? lang === "ms"
      ? "PERINGATAN WAKTU"
      : "TIME WARNING"
    : lang === "ms"
      ? "WAKTU SOLAT"
      : "PRAYER TIME";

  timeEl.textContent = payload.time_str;
  titleEl.textContent = lang === "ms" ? payload.title_ms : payload.title_en;
  subEl.textContent = lang === "ms" ? payload.subtitle_ms : payload.subtitle_en;

  if (hideTimer !== null) {
    clearTimeout(hideTimer);
    hideTimer = null;
  }
  if (payload.auto_hide_secs > 0) {
    hideTimer = window.setTimeout(() => {
      dismiss();
    }, payload.auto_hide_secs * 1000);
  }

  if (payload.play_audio && !payload.mute_all) {
    playTone(payload.kind, payload.audio_mode);
  }
}

document.getElementById("ov-close")!.addEventListener("click", (e) => {
  e.preventDefault();
  e.stopPropagation();
  void dismiss();
});

document.getElementById("ov-mute")!.addEventListener("click", async (e) => {
  e.preventDefault();
  e.stopPropagation();
  stopAudio();
  try {
    await invoke("toggle_mute");
  } catch {
    // Abaikan jika gagal
  }
});

listen<OverlayAlertPayload>("solat-alert", (event) => {
  renderAlert(event.payload);
});
