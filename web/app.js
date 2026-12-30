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

// 4-Edge Dock Position switcher (Bottom / Top / Left / Right)
const desktopStage = document.getElementById("desktopStage");
document.querySelectorAll("[data-dock-edge]").forEach((btn) => {
  btn.addEventListener("click", () => {
    const edge = btn.dataset.dockEdge;
    document.querySelectorAll("[data-dock-edge]").forEach((b) => b.classList.toggle("active", b === btn));
    liveDock.classList.remove("edge-top", "edge-left", "edge-right");
    desktopStage.classList.remove("dock-top", "dock-left", "dock-right");
    if (edge !== "bottom") {
      liveDock.classList.add(`edge-${edge}`);
      desktopStage.classList.add(`dock-${edge}`);
    }
    showToast(`Glass Dock snapped to ${edge.toUpperCase()} edge`);
  });
});

// Independent Dock Background presets
document.querySelectorAll("[data-dock-bg]").forEach((btn) => {
  btn.addEventListener("click", () => {
    const bg = btn.dataset.dockBg;
    document.querySelectorAll("[data-dock-bg]").forEach((b) => b.classList.toggle("active", b === btn));
    liveDock.classList.remove("bg-clear", "bg-dark", "bg-light", "bg-oled", "bg-ocean", "bg-plum");
    if (bg !== "island") liveDock.classList.add(`bg-${bg}`);
    showToast(`Dock background: ${btn.title}`);
  });
});

// Live 13-Skin Oneko Cursor Cat inside Desktop Stage
const ONEKO_SKINS = [
  ["calico", "Calico"], ["oneko", "Classic"], ["black", "Black"], ["tora-x11", "Tabby"],
  ["catppuccin", "Catppuccin"], ["gray", "Gray"], ["silver", "Silver"], ["sakura", "Sakura"],
  ["maia", "Maia"], ["vaporwave", "Vaporwave"], ["fox", "Fox"], ["bunny", "Bunny"], ["dog", "Dog"],
];
const onekoEl = document.getElementById("stageOneko");
const onekoGrid = document.getElementById("onekoGrid");
const catToggle = document.getElementById("catToggle");
let catOn = true, catX = 420, catY = 180, targetX = 420, targetY = 180, catFrame = 0, catIdle = 0;

if (onekoGrid && onekoEl) {
  ONEKO_SKINS.forEach(([id, label], idx) => {
    const b = document.createElement("button");
    b.type = "button";
    b.className = "oneko-card" + (idx === 0 ? " active" : "");
    b.innerHTML = `<span class="oneko-spr" style="background-image:url('assets/pets/${id}.png')"></span><span>${label}</span>`;
    b.addEventListener("click", () => {
      onekoGrid.querySelectorAll(".oneko-card").forEach((c) => c.classList.toggle("active", c === b));
      onekoEl.style.backgroundImage = `url('assets/pets/${id}.png')`;
      if (!catOn) { catOn = true; onekoEl.classList.remove("hidden"); catToggle.classList.add("active"); catToggle.textContent = "Oneko On"; }
      showToast(`Oneko skin: ${label}`);
    });
    onekoGrid.appendChild(b);
  });

  catToggle?.addEventListener("click", () => {
    catOn = !catOn;
    catToggle.classList.toggle("active", catOn);
    catToggle.textContent = catOn ? "Oneko On" : "Oneko Off";
    onekoEl.classList.toggle("hidden", !catOn);
  });

  desktopStage?.addEventListener("mousemove", (e) => {
    const r = desktopStage.getBoundingClientRect();
    targetX = Math.max(16, Math.min(r.width - 48, e.clientX - r.left + 12));
    targetY = Math.max(16, Math.min(r.height - 48, e.clientY - r.top + 12));
  });

  // Oneko 8x4 sprite frame coordinates (same grid as real Rust engine)
  const SPR = {
    idle: [[-3, -3]],
    sleep: [[-2, 0], [-2, -1]],
    N: [[-1, -2], [-1, -3]], NE: [[0, -2], [0, -3]],
    E: [[-3, 0], [-3, -1]], SE: [[-5, -1], [-5, -2]],
    S: [[-6, -3], [-7, -2]], SW: [[-5, -3], [-6, -1]],
    W: [[-4, -2], [-4, -3]], NW: [[-1, 0], [-1, -1]],
  };
  setInterval(() => {
    if (!catOn) return;
    const dx = targetX - catX, dy = targetY - catY, dist = Math.hypot(dx, dy);
    catFrame += 1;
    let state = "idle";
    if (dist > 28) {
      catIdle = 0;
      const spd = 9;
      catX += (dx / dist) * spd;
      catY += (dy / dist) * spd;
      const dir = (dy / dist < -0.5 ? "N" : dy / dist > 0.5 ? "S" : "") + (dx / dist > 0.5 ? "E" : dx / dist < -0.5 ? "W" : "");
      state = dir || "E";
    } else {
      catIdle += 1;
      state = catIdle > 26 ? "sleep" : "idle";
    }
    const frames = SPR[state] || SPR.idle;
    const [sx, sy] = frames[(state === "sleep" ? Math.floor(catFrame / 4) : catFrame) % frames.length];
    onekoEl.style.left = `${catX.toFixed(0)}px`;
    onekoEl.style.top = `${catY.toFixed(0)}px`;
    onekoEl.style.backgroundPosition = `${sx * 32}px ${sy * 32}px`;
  }, 95);
}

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
  toolOut.textContent = 'Copied: "FiNotch — 3.78 MB native Rust"';
  showToast("OCR text copied to clipboard");
});
document.getElementById("simHex").addEventListener("click", () => {
  toolOut.textContent = "Copied: #2BE4EA · rgb(43, 228, 234)";
  showToast("HEX #2BE4EA copied");
});

// Instant AI command parser + Live Thinking animation demo (v1.7.0)
const cmdForm = document.getElementById("cmdForm");
const cmdInput = document.getElementById("cmdInput");
const cmdOut = document.getElementById("cmdOut");
const cmdSubmit = document.getElementById("cmdSubmit");
let thinkTimer = null, thinkElapsed = null;

function stopThinking(note = "Cancelled.") {
  if (thinkTimer) { clearTimeout(thinkTimer); thinkTimer = null; }
  if (thinkElapsed) { clearInterval(thinkElapsed); thinkElapsed = null; }
  if (cmdSubmit) cmdSubmit.textContent = "Send";
  cmdOut.textContent = note;
}

function runAskDemo(raw) {
  const q = raw.trim();
  if (!q) return;
  const low = q.toLowerCase();
  if (low.includes("timer") || low.includes("pomodoro")) {
    stopThinking("Timer started 25m (local, 0 API key) ✓");
    showToast("Timer started via local parser");
  } else if (low.includes("health")) {
    stopThinking("Battery MSI: 85% healthy · KINGSTON SSD: Healthy · ADATA SSD: Healthy");
    showToast("No-admin Battery & SSD Health check ✓");
  } else if (low.includes("sampah")) {
    stopThinking("Safe temp caches: ~840 MB (%TEMP% + Recycle Bin) · Type clean temp");
    showToast("Read-only junk scan complete");
  } else if (low.includes("cek pc") || low.includes("cpu") || low.includes("ram")) {
    stopThinking("CPU 12% · RAM 7.4/16 GB (46%) · C: 112/476 GB free");
    showToast("Live PC readout (0 API key)");
  } else if (low.includes("sholat") || low.includes("salat") || low.includes("prayer")) {
    stopThinking("Next prayer: Subuh 04:12 (Kemenag RI offline)");
    showToast("Next prayer: Subuh 04:12");
  } else if (low.includes("15*4800") || low.includes("hitung")) {
    stopThinking("15 * 4800 = 72000");
  } else if (low.includes("tugas")) {
    stopThinking(`Saved to data\\todos.json: ${q.replace(/^tugas\s*/i, "")}`);
    showToast("Task persisted to todos.json");
  } else {
    stopThinking("");
    const t0 = Date.now();
    if (cmdSubmit) cmdSubmit.textContent = "Stop";
    const renderThink = () => {
      const s = ((Date.now() - t0) / 1000).toFixed(1);
      cmdOut.innerHTML = `<span class="think-dots"><i></i><i></i><i></i></span><span>Gemini sedang berpikir… ${s}s</span>`;
    };
    renderThink();
    thinkElapsed = setInterval(renderThink, 150);
    thinkTimer = setTimeout(() => {
      stopThinking(`Reply: "${q}" processed via Gemini (auto-rotate DPAPI ready) · [Copy]`);
      showToast("AI replied — ready to copy ✓");
    }, 2100);
  }
}

cmdForm.addEventListener("submit", (e) => {
  e.preventDefault();
  if (thinkTimer) { stopThinking("Dibatalkan."); return; }
  runAskDemo(cmdInput.value);
  cmdInput.value = "";
});

document.querySelectorAll("[data-ai-chip]").forEach((chip) => {
  chip.addEventListener("click", () => runAskDemo(chip.dataset.aiChip));
});

document.getElementById("simMcp").addEventListener("click", () => {
  showToast("MCP notch_notify: Build finished (3.78 MB) ✓");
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
    hero_lead: "Notch Dynamic Island, glass dock 4 sisi, dan 13 hewan desktop untuk Windows 10 & 11. Dibangun dengan Rust tanpa WebView.",
    cta_download: "Unduh untuk Windows",
    cta_github: "Lihat di GitHub",
    m_size: "Satu binary",
    m_ram: "RAM idle",
    m_webview: "WebView / Electron",
    m_tests: "Test lulus",
    sb_style: "Gaya notch",
    sb_dock: "Preset dock",
    sb_hint: "Klik notch di atas, ganti tab, coba Pomodoro, Minum, OCR, MCP & Dock.",
    feat_title: "Semua fitur gratis. Native & MIT.",
    feat_sub: "Tangkapan layar asli dari FiNotch di Windows 11."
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

// ==== Auto-Sliding Feature Gallery + Drag + Dots + Arrows ====
(function initFeatureCarousel() {
  const track = document.getElementById("featTrack");
  if (!track) return;
  const slides = Array.from(track.querySelectorAll(".slide-card"));
  const dotsWrap = document.getElementById("featDots");
  const countEl = document.getElementById("featCount");
  const prevBtn = document.getElementById("featPrev");
  const nextBtn = document.getElementById("featNext");
  let idx = 0, paused = false;

  slides.forEach((_, i) => {
    const d = document.createElement("button");
    d.type = "button";
    d.className = "c-dot" + (i === 0 ? " active" : "");
    d.setAttribute("aria-label", `Go to slide ${i + 1}`);
    d.addEventListener("click", () => go(i));
    dotsWrap.appendChild(d);
  });
  const dots = Array.from(dotsWrap.querySelectorAll(".c-dot"));

  function updateUI(i) {
    idx = (i + slides.length) % slides.length;
    if (countEl) countEl.textContent = `${String(idx + 1).padStart(2, "0")} / ${String(slides.length).padStart(2, "0")}`;
    dots.forEach((d, k) => d.classList.toggle("active", k === idx));
  }
  function go(i) {
    updateUI(i);
    const step = slides[0].offsetWidth + 16;
    track.scrollTo({ left: idx * step, behavior: "smooth" });
  }
  prevBtn?.addEventListener("click", () => go(idx - 1));
  nextBtn?.addEventListener("click", () => go(idx + 1));
  track.addEventListener("mouseenter", () => { paused = true; });
  track.addEventListener("mouseleave", () => { paused = false; });
  track.addEventListener("touchstart", () => { paused = true; }, { passive: true });
  track.addEventListener("scroll", () => {
    const step = slides[0].offsetWidth + 16;
    if (step > 0) updateUI(Math.round(track.scrollLeft / step));
  }, { passive: true });

  // Gentle auto-slide every 4.2s unless hovered or reduced-motion
  if (!window.matchMedia("(prefers-reduced-motion: reduce)").matches) {
    setInterval(() => { if (!paused) go(idx + 1); }, 4200);
  }
})();

// ==== Interactive 3D Honest Comparison Deck + Category Filter ====
(function initCompareDeck() {
  const track = document.getElementById("cmpTrack");
  if (!track) return;
  const cards = Array.from(track.querySelectorAll(".cmp-card"));
  const prevBtn = document.getElementById("cmpPrev");
  const nextBtn = document.getElementById("cmpNext");

  prevBtn?.addEventListener("click", () => track.scrollBy({ left: -346, behavior: "smooth" }));
  nextBtn?.addEventListener("click", () => track.scrollBy({ left: 346, behavior: "smooth" }));

  // Subtle 3D perspective tilt on hover
  if (!window.matchMedia("(prefers-reduced-motion: reduce)").matches) {
    cards.forEach((card) => {
      card.addEventListener("mousemove", (e) => {
        const r = card.getBoundingClientRect();
        const x = (e.clientX - r.left) / r.width - 0.5;
        const y = (e.clientY - r.top) / r.height - 0.5;
        card.style.transform = `perspective(900px) rotateX(${(-y * 5.5).toFixed(2)}deg) rotateY(${(x * 6.5).toFixed(2)}deg) translateY(-4px)`;
      });
      card.addEventListener("mouseleave", () => {
        card.style.transform = "";
      });
    });
  }

  // Category filter pills highlight matching cards smoothly
  document.querySelectorAll("[data-cmp]").forEach((pill) => {
    pill.addEventListener("click", () => {
      const tag = pill.dataset.cmp;
      document.querySelectorAll("[data-cmp]").forEach((p) => p.classList.toggle("active", p === pill));
      cards.forEach((c) => {
        const match = tag === "all" || (c.dataset.tags || "").split(" ").includes(tag);
        c.classList.toggle("dim", !match);
      });
    });
  });
})();

// ==== Smooth SaaS Scroll Reveal ====
(function initReveal() {
  const items = document.querySelectorAll(".reveal");
  if (!("IntersectionObserver" in window) || window.matchMedia("(prefers-reduced-motion: reduce)").matches) {
    items.forEach((el) => el.classList.add("in"));
    return;
  }
  const io = new IntersectionObserver((entries) => {
    entries.forEach((ent) => {
      if (ent.isIntersecting) {
        ent.target.classList.add("in");
        io.unobserve(ent.target);
      }
    });
  }, { threshold: 0.08 });
  items.forEach((el) => io.observe(el));
})();
