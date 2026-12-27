(() => {
  const PIP_SVG = `
    <svg viewBox="0 0 32 26" aria-hidden="true">
      <path d="M8 9 L11 3 L15 7.5 L17 7.5 L21 3 L24 9 C26.5 10 27.5 13 27.5 16 C27.5 21.2 23.2 24 16 24 C8.8 24 4.5 21.2 4.5 16 C4.5 13 5.5 10 8 9 Z"
        fill="rgba(255,255,255,0.14)" stroke="rgba(255,255,255,0.45)" stroke-width="1.2"/>
      <g class="pupils">
        <rect class="eye eye-normal" x="10.2" y="12.2" width="3.4" height="6.2" rx="1.7"/>
        <rect class="eye eye-normal" x="18.4" y="12.2" width="3.4" height="6.2" rx="1.7"/>
        <path class="eye-happy" d="M9.6 16 Q11.9 12.2 14.2 16"/>
        <path class="eye-happy" d="M17.8 16 Q20.1 12.2 22.4 16"/>
      </g>
      <rect x="13.8" y="20" width="4.4" height="1.5" rx="0.75" fill="rgba(255,255,255,0.55)"/>
    </svg>`;

  const shell = document.createElement("div");
  shell.className = "fn-notch-shell";
  shell.innerHTML = `
    <div class="fn-notch" id="fnTopNotch" role="region" aria-label="FiNotch live interactive island">
      <button class="fn-closed-bar" id="fnTopToggle" type="button" aria-expanded="false" title="Hover or click to open FiNotch">
        <span class="fn-pip" id="fnPipClosed">${PIP_SVG}</span>
        <span id="fnTopClock">13:15</span>
        <span class="fn-eq" id="fnTopEq"><i></i><i></i><i></i></span>
      </button>
      <div class="fn-body">
        <div class="fn-head">
          <span class="fn-pip" id="fnPipOpen">${PIP_SVG}</span>
          <div class="fn-tabs" role="tablist">
            <button class="fn-tab active" data-fntab="home" type="button">Home</button>
            <button class="fn-tab" data-fntab="ask" type="button">Ask FiNotch</button>
            <button class="fn-tab" data-fntab="search" type="button">Search</button>
            <button class="fn-tab" data-fntab="mcp" type="button">MCP</button>
          </div>
          <div class="fn-head-right">
            <span id="fnOpenClock">13:15</span>
            <button class="fn-close" id="fnTopClose" type="button" aria-label="Close notch">✕</button>
          </div>
        </div>

        <div class="fn-pane active" data-fnpane="home">
          <div class="fn-card fn-home-music">
            <div style="display:flex;align-items:center;gap:10px">
              <div style="width:40px;height:40px;border-radius:10px;background:linear-gradient(135deg,#333845,#17191f);border:1px solid rgba(255,255,255,.16);display:grid;place-items:center;font-size:18px">♪</div>
              <div style="min-width:0">
                <div style="font-size:13px;font-weight:700;white-space:nowrap;overflow:hidden;text-overflow:ellipsis">Midnight Glass</div>
                <div style="font-size:11px;color:rgba(225,230,240,.6)">FiNotch Live · Synced Lyrics</div>
              </div>
            </div>
            <div style="height:3px;border-radius:99px;background:rgba(255,255,255,.14);overflow:hidden;margin:10px 0">
              <div style="width:54%;height:100%;background:#f5f7fa"></div>
            </div>
            <div style="display:flex;gap:8px;align-items:center">
              <button class="fn-btn-w" id="fnPlayBtn" type="button">Pause</button>
              <span style="font-size:11px;color:rgba(220,226,236,.6)">01:42 / 03:18</span>
            </div>
          </div>
          <div class="fn-card fn-home-info">
            <div>
              <div style="font-size:10.5px;letter-spacing:1.2px;text-transform:uppercase;color:rgba(220,226,236,.55)">Prayer · Kemenag RI</div>
              <div style="font-size:18px;font-weight:800;margin-top:2px">Ashar 15:18</div>
            </div>
            <div style="border-top:1px solid rgba(255,255,255,.1);padding-top:8px">
              <div style="font-size:10.5px;color:rgba(220,226,236,.55)">Weather · Surabaya</div>
              <div style="font-size:15px;font-weight:700">29°C · Cerah</div>
            </div>
          </div>
          <div class="fn-card fn-home-water">
            <div style="font-size:10.5px;letter-spacing:1.2px;text-transform:uppercase;color:rgba(220,226,236,.55)">Water Today</div>
            <div style="font-size:20px;font-weight:800" id="fnWaterTxt">1.0 L / 2.0 L</div>
            <button class="fn-btn-w" id="fnWaterBtn" type="button">+250 ml</button>
          </div>
        </div>

        <div class="fn-pane fn-ask-wrap" data-fnpane="ask">
          <div class="fn-ask-reply" id="fnAskReply">
            Halo! Aku <b>Pip</b> dari <b>Ask FiNotch</b>. Coba ketik perintah lokal seperti <code>timer 10 menit</code>, <code>volume 40%</code>, <code>sholat</code>, atau tanya tentang <b>9Router / Gemini DPAPI</b>.
          </div>
          <div style="display:flex;gap:5px;flex-wrap:wrap">
            <button class="fn-chip-sm" data-prompt="timer 10 menit" type="button">timer 10 menit</button>
            <button class="fn-chip-sm" data-prompt="sholat" type="button">sholat</button>
            <button class="fn-chip-sm" data-prompt="volume 40%" type="button">volume 40%</button>
            <button class="fn-chip-sm" data-prompt="9router" type="button">9Router / DPAPI</button>
          </div>
          <form class="fn-input-row" id="fnAskForm">
            <input class="fn-input" id="fnAskInput" type="text" placeholder="Tanya FiNotch atau ketik perintah…" autocomplete="off" />
            <button class="fn-btn-w" type="submit">Kirim</button>
          </form>
        </div>

        <div class="fn-pane fn-ask-wrap" data-fnpane="search">
          <div class="fn-input-row" style="align-items:center">
            <input class="fn-input" id="fnSearchInput" type="text" placeholder="Cari file cepat tanpa Bing (164 ms warm)…" autocomplete="off" />
            <button class="fn-chip-sm on" data-drv="all" type="button">All</button>
            <button class="fn-chip-sm" data-drv="C:" type="button">C:</button>
            <button class="fn-chip-sm" data-drv="D:" type="button">D:</button>
            <button class="fn-chip-sm" data-drv="E:" type="button">E:</button>
          </div>
          <div class="fn-ask-reply" id="fnSearchRes" style="font-size:12px"></div>
        </div>

        <div class="fn-pane" data-fnpane="mcp" style="align-items:center">
          <div class="fn-card" style="flex:1.4;height:100%">
            <div style="font-size:11px;color:rgba(220,226,236,.55)">127.0.0.1:47321/mcp · JSON-RPC 2.0</div>
            <pre style="margin:6px 0 0;font-size:11.5px;color:#eef2f7;font-family:Consolas,monospace;white-space:pre-wrap">{"method":"tools/call","params":{"name":"notch_progress","arguments":{"label":"cargo build --release","percent":100}}}</pre>
          </div>
          <div class="fn-card" style="flex:0.8;height:100%;align-items:center;justify-content:center;gap:10px;text-align:center">
            <div style="font-size:12px;color:rgba(225,230,240,.75)">8 tools siap untuk Antigravity, Claude &amp; Cursor</div>
            <button class="fn-btn-w" id="fnMcpBtn" type="button">Send Live Toast</button>
          </div>
        </div>
      </div>
    </div>
    <div class="fn-toast" id="fnTopToast"></div>
  `;
  document.body.prepend(shell);

  const notch = document.getElementById("fnTopNotch");
  const toggle = document.getElementById("fnTopToggle");
  const closeBtn = document.getElementById("fnTopClose");
  const toastEl = document.getElementById("fnTopToast");
  const pips = [document.getElementById("fnPipClosed"), document.getElementById("fnPipOpen")];

  let toastTimer, happyTimer, sleepTimer, openTimer;
  function flashToast(msg) {
    toastEl.textContent = msg;
    toastEl.classList.add("show");
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => toastEl.classList.remove("show"), 2600);
  }
  function makeHappy(ms = 1800) {
    pips.forEach((p) => { p.classList.remove("sleep"); p.classList.add("happy"); });
    clearTimeout(happyTimer);
    happyTimer = setTimeout(() => pips.forEach((p) => p.classList.remove("happy")), ms);
  }
  function setOpen(open) {
    notch.classList.toggle("open", open);
    toggle.setAttribute("aria-expanded", String(open));
  }

  // Open on click or gentle hover; close on outside click or Escape
  toggle.addEventListener("click", () => setOpen(true));
  toggle.addEventListener("mouseenter", () => { openTimer = setTimeout(() => setOpen(true), 240); });
  toggle.addEventListener("mouseleave", () => clearTimeout(openTimer));
  closeBtn.addEventListener("click", (e) => { e.stopPropagation(); setOpen(false); });
  document.addEventListener("click", (e) => { if (notch.classList.contains("open") && !notch.contains(e.target)) setOpen(false); });
  document.addEventListener("keydown", (e) => { if (e.key === "Escape") setOpen(false); });

  // Living Pip: natural blink + eye cursor tracking + sleepy idle!
  setInterval(() => {
    if (pips[0].classList.contains("happy")) return;
    pips.forEach((p) => p.classList.add("blink"));
    setTimeout(() => pips.forEach((p) => p.classList.remove("blink")), 150);
  }, 3600);

  document.addEventListener("mousemove", (e) => {
    pips.forEach((p) => {
      p.classList.remove("sleep");
      const r = p.getBoundingClientRect();
      const dx = Math.max(-1.6, Math.min(1.6, (e.clientX - (r.left + r.width / 2)) / 240));
      const dy = Math.max(-1.1, Math.min(1.1, (e.clientY - (r.top + r.height / 2)) / 220));
      const g = p.querySelector(".pupils");
      if (g) g.style.transform = `translate(${dx.toFixed(2)}px, ${dy.toFixed(2)}px)`;
    });
    clearTimeout(sleepTimer);
    sleepTimer = setTimeout(() => pips.forEach((p) => p.classList.add("sleep")), 15000);
  });

  // Live clock
  function tickClock() {
    const t = new Date().toLocaleTimeString([], { hour: "2-digit", minute: "2-digit", hour12: false });
    document.getElementById("fnTopClock").textContent = t;
    document.getElementById("fnOpenClock").textContent = t;
  }
  tickClock();
  setInterval(tickClock, 15000);

  // Tabs
  shell.querySelectorAll(".fn-tab").forEach((btn) => {
    btn.addEventListener("click", () => {
      const k = btn.dataset.fntab;
      shell.querySelectorAll(".fn-tab").forEach((b) => b.classList.toggle("active", b === btn));
      shell.querySelectorAll(".fn-pane").forEach((p) => p.classList.toggle("active", p.dataset.fnpane === k));
      if (k === "ask") document.getElementById("fnAskInput").focus();
      if (k === "search") renderSearch();
    });
  });

  // Home interactions
  let playing = true;
  document.getElementById("fnPlayBtn").addEventListener("click", (e) => {
    playing = !playing;
    e.currentTarget.textContent = playing ? "Pause" : "Play";
    document.getElementById("fnTopEq").classList.toggle("paused", !playing);
  });
  let ml = 1000;
  document.getElementById("fnWaterBtn").addEventListener("click", () => {
    ml = ml >= 2000 ? 0 : ml + 250;
    document.getElementById("fnWaterTxt").textContent = `${(ml / 1000).toFixed(1)} L / 2.0 L`;
    makeHappy();
    flashToast(ml === 0 ? "Water counter reset" : `Logged +250 ml · ${(ml / 1000).toFixed(2)} L today`);
  });

  // Ask FiNotch interactive simulation
  const replyEl = document.getElementById("fnAskReply");
  const askInput = document.getElementById("fnAskInput");
  function handleAsk(raw) {
    const q = raw.trim();
    if (!q) return;
    const low = q.toLowerCase();
    let ans = `FiNotch akan meneruskan <b>“${q.replace(/</g, "&lt;")}”</b> ke provider pilihanmu (Ollama, Gemini, OpenRouter, Groq, OpenAI, atau 9Router) dengan kunci terenkripsi <b>Windows DPAPI</b>.`;
    if (low.includes("timer")) ans = "✅ <b>Timer started for 10 min.</b> Berjalan lokal tanpa API key.";
    else if (low.includes("vol")) ans = "🔊 <b>Volume set to 40%.</b> Langsung lewat Windows Core Audio API.";
    else if (low.includes("sholat") || low.includes("salat")) ans = "🕌 <b>Ashar pukul 15:18</b> (perhitungan offline Kemenag RI — tanpa internet).";
    else if (low.includes("9router") || low.includes("key")) ans = "🔐 Buka <b>Gerigi kiri atas notch → AI → AI provider & key</b>. Pilih preset <b>9Router / Custom</b>, lalu klik <b>Paste key</b> (disimpan DPAPI di <code>ai_key.json</code>).";
    replyEl.innerHTML = `<div style="color:rgba(220,226,236,.6);margin-bottom:4px">Kamu: ${q.replace(/</g, "&lt;")}</div><div>${ans}</div>`;
    makeHappy(2400);
    askInput.value = "";
  }
  document.getElementById("fnAskForm").addEventListener("submit", (e) => { e.preventDefault(); handleAsk(askInput.value); });
  shell.querySelectorAll("[data-prompt]").forEach((b) => b.addEventListener("click", () => handleAsk(b.dataset.prompt)));

  // Search Drive Filter demo (with real measured 164 ms!)
  const SAMPLE_FILES = [
    ["C:", "README.md", "C:\\Users\\luthf\\Documents"],
    ["D:", "proposal-final.pdf", "D:\\Kuliah\\Skripsi"],
    ["E:", "finotch.exe", "E:\\FiNotch\\dist"],
    ["E:", "render_trailer_v3.py", "E:\\FiNotch\\scripts"],
    ["E:", "finotch-showcase-v3.mp4", "E:\\FiNotch\\dist"],
    ["D:", "design-notes.docx", "D:\\Work"],
  ];
  let curDrv = "all";
  function renderSearch() {
    const q = (document.getElementById("fnSearchInput").value || "").toLowerCase();
    const list = SAMPLE_FILES.filter(([d, n]) => (curDrv === "all" || d === curDrv) && (!q || n.toLowerCase().includes(q)));
    document.getElementById("fnSearchRes").innerHTML = list.length
      ? list.map(([d, n, p]) => `<div style="display:flex;justify-content:space-between;padding:4px 0;border-bottom:1px solid rgba(255,255,255,.06)"><span><b>${n}</b></span><span style="color:rgba(220,226,236,.55)">${p}</span></div>`).join("") + `<div style="margin-top:6px;font-size:11px;color:rgba(220,226,236,.6)">⚡ Measured warm SystemIndex COM: <b>164 ms</b> for 40 files · zero Bing/WebView</div>`
      : `<div style="color:rgba(220,226,236,.55)">No matches on ${curDrv}.</div>`;
  }
  document.getElementById("fnSearchInput").addEventListener("input", renderSearch);
  shell.querySelectorAll("[data-drv]").forEach((b) => b.addEventListener("click", () => {
    curDrv = b.dataset.drv;
    shell.querySelectorAll("[data-drv]").forEach((x) => x.classList.toggle("on", x === b));
    renderSearch();
  }));

  // MCP Live Toast
  document.getElementById("fnMcpBtn").addEventListener("click", () => {
    makeHappy(2000);
    flashToast("MCP ✓ cargo build --release · 100% (3.49 MB)");
  });
})();
