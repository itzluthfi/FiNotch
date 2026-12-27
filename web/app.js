const island = document.getElementById("liveIsland");
const islandToggle = document.getElementById("islandToggle");
const islandClose = document.getElementById("islandClose");
const liveDock = document.getElementById("liveDock");
const toast = document.getElementById("stageToast");
let toastTimer;

function showToast(msg) {
  toast.textContent = msg;
  toast.classList.add("show");
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => toast.classList.remove("show"), 2600);
}

// Expand / collapse island
function setExpanded(open) {
  island.classList.toggle("expanded", open);
  islandToggle.setAttribute("aria-expanded", String(open));
}
islandToggle.addEventListener("click", () => setExpanded(true));
islandClose.addEventListener("click", () => setExpanded(false));

// Tab switcher
document.querySelectorAll(".i-tab").forEach((btn) => {
  btn.addEventListener("click", () => {
    const id = btn.dataset.tab;
    document.querySelectorAll(".i-tab").forEach((b) => b.classList.toggle("active", b === btn));
    document.querySelectorAll(".i-pane").forEach((p) => p.classList.toggle("active", p.dataset.pane === id));
  });
});

// Shape & Dock preset toolbar
document.querySelectorAll("[data-notch-shape]").forEach((btn) => {
  btn.addEventListener("click", () => {
    document.querySelectorAll("[data-notch-shape]").forEach((b) => b.classList.toggle("active", b === btn));
    island.classList.remove("hanging", "floating");
    island.classList.add(btn.dataset.notchShape);
  });
});

const edgeBtn = document.getElementById("edgeToggle");
edgeBtn.addEventListener("click", () => {
  edgeBtn.classList.toggle("active");
  island.classList.toggle("edge-on");
});

document.querySelectorAll("[data-dock-preset]").forEach((btn) => {
  btn.addEventListener("click", () => {
    document.querySelectorAll("[data-dock-preset]").forEach((b) => b.classList.toggle("active", b === btn));
    liveDock.classList.remove("glass", "minimal", "notch", "windows");
    liveDock.classList.add(btn.dataset.dockPreset);
  });
});

// Live clock
function updateClock() {
  const now = new Date();
  document.getElementById("liveClock").textContent = now.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit", hour12: false });
}
updateClock();
setInterval(updateClock, 15000);

// Music play/pause toggle
let playing = true;
const playBtn = document.getElementById("playBtn");
const miniEq = document.getElementById("miniEq");
playBtn.addEventListener("click", () => {
  playing = !playing;
  playBtn.textContent = playing ? "⏸" : "▶";
  miniEq.classList.toggle("paused", !playing);
});

// Water tracker
let cups = 3;
const waterBtn = document.getElementById("waterBtn");
const waterCups = document.getElementById("waterCups");
const waterFill = document.getElementById("waterFill");
waterBtn.addEventListener("click", () => {
  cups = cups >= 8 ? 0 : cups + 1;
  waterCups.textContent = String(cups);
  waterFill.style.width = `${Math.min(100, (cups / 8) * 100)}%`;
  showToast(cups === 0 ? "Water counter reset" : `Logged +250 ml (${cups}/8 cups)`);
});

// Focus timer (Pomodoro / Countdown / Stopwatch)
let modeMins = 25;
let seconds = 25 * 60;
let timerId = null;
const pomoTime = document.getElementById("pomoTime");
const pomoStart = document.getElementById("pomoStart");

function renderTime() {
  const m = Math.floor(seconds / 60);
  const s = seconds % 60;
  pomoTime.textContent = `${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}`;
}

document.querySelectorAll(".pm").forEach((b) => {
  b.addEventListener("click", () => {
    clearInterval(timerId);
    timerId = null;
    pomoStart.textContent = "Start";
    document.querySelectorAll(".pm").forEach((x) => x.classList.toggle("active", x === b));
    modeMins = Number(b.dataset.mins);
    seconds = modeMins * 60;
    renderTime();
  });
});

pomoStart.addEventListener("click", () => {
  if (timerId) {
    clearInterval(timerId);
    timerId = null;
    pomoStart.textContent = "Start";
    return;
  }
  pomoStart.textContent = "Pause";
  timerId = setInterval(() => {
    if (modeMins === 0) {
      seconds += 1;
    } else if (seconds > 0) {
      seconds -= 1;
    } else {
      clearInterval(timerId);
      timerId = null;
      pomoStart.textContent = "Start";
      showToast("Focus session complete!");
    }
    renderTime();
  }, 1000);
});

// Tools OCR / HEX simulation
const toolOut = document.getElementById("toolOut");
document.getElementById("simOcr").addEventListener("click", () => {
  toolOut.textContent = 'Copied: "FiNotch — 3.50 MB native Rust"';
  showToast("OCR text copied to clipboard");
});
document.getElementById("simHex").addEventListener("click", () => {
  toolOut.textContent = "Copied: #2BE4EA · rgb(43, 228, 234)";
  showToast("HEX #2BE4EA copied");
});

// Instant AI command parser simulation
const cmdForm = document.getElementById("cmdForm");
const cmdInput = document.getElementById("cmdInput");
const cmdOut = document.getElementById("cmdOut");
cmdForm.addEventListener("submit", (e) => {
  e.preventDefault();
  const q = cmdInput.value.trim().toLowerCase();
  if (!q) return;
  if (q.includes("timer") || q.includes("pomodoro")) {
    cmdOut.textContent = "Action → Started focus timer (local, no API key)";
    showToast("Timer started via local parser");
  } else if (q.includes("vol")) {
    cmdOut.textContent = "Action → Volume adjusted locally";
    showToast("Volume updated");
  } else if (q.includes("sholat") || q.includes("salat") || q.includes("prayer")) {
    cmdOut.textContent = "Next prayer: Subuh 04:12 (Kemenag RI offline)";
    showToast("Next prayer: Subuh 04:12");
  } else {
    cmdOut.textContent = `Queued to BYOK AI: "${cmdInput.value.trim()}"`;
  }
  cmdInput.value = "";
});

document.getElementById("simMcp").addEventListener("click", () => {
  showToast("MCP notch_notify: Build finished (3.50 MB) ✓");
});

// Controls tiles
document.querySelectorAll("[data-ctl]").forEach((tile) => {
  tile.addEventListener("click", () => {
    tile.classList.toggle("active");
    const on = tile.classList.contains("active");
    tile.querySelector("small").textContent = on ? "On" : "Off";
  });
});

// Copy MCP config
document.getElementById("copyMcp").addEventListener("click", async () => {
  const txt = document.getElementById("mcpSnippet").innerText;
  try {
    await navigator.clipboard.writeText(txt);
    showToast("MCP config copied");
  } catch {
    showToast("Select & copy manually");
  }
});

// QRIS Modal
const qrisModal = document.getElementById("qrisModal");
function openQris() { qrisModal.hidden = false; }
function closeQris() { qrisModal.hidden = true; }
document.getElementById("supportBtn").addEventListener("click", openQris);
document.getElementById("footerSupport").addEventListener("click", openQris);
document.getElementById("qrisClose").addEventListener("click", closeQris);
qrisModal.addEventListener("click", (e) => { if (e.target === qrisModal) closeQris(); });

// Simple EN / ID switcher
const I18N = {
  id: {
    nav_try: "Coba",
    nav_features: "Fitur",
    nav_mcp: "MCP",
    nav_compare: "Bandingkan",
    nav_shortcuts: "Pintasan",
    nav_support: "Dukung",
    nav_download: "Unduh",
    hero_title: "Tepi atas layarmu, akhirnya berguna.",
    hero_lead: "Notch Dynamic Island dan glass dock bergaya macOS dalam satu file Rust 3,46 MB. Musik + lirik, OCR offline, Pomodoro, jadwal shalat Kemenag RI, tracker minum, dan server MCP lokal.",
    cta_download: "Unduh finotch.exe",
    cta_github: "Lihat di GitHub",
    m_size: "Satu binary",
    m_ram: "RAM privat (idle)",
    m_webview: "WebView / Electron",
    m_tests: "Test lulus",
    sb_style: "Gaya notch",
    sb_dock: "Preset dock",
    sb_hint: "Klik notch di atas untuk membukanya, ganti tab, coba Pomodoro, Minum, OCR, MCP & preset Dock.",
    feat_title: "Semua yang di tempat lain Pro — gratis & native.",
    feat_sub: "Tangkapan layar asli yang digambar langsung oleh FiNotch memakai Direct2D & Windows.UI.Composition."
  }
};
const enSnap = {};
document.querySelectorAll("[data-i18n]").forEach((el) => { enSnap[el.dataset.i18n] = el.textContent; });
let lang = "en";
const langBtn = document.getElementById("langToggle");
langBtn.addEventListener("click", () => {
  lang = lang === "en" ? "id" : "en";
  langBtn.textContent = lang === "en" ? "ID" : "EN";
  document.querySelectorAll("[data-i18n]").forEach((el) => {
    el.textContent = lang === "id" ? I18N.id[el.dataset.i18n] : enSnap[el.dataset.i18n];
  });
});
