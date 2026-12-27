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

  const IC = {
    gear: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9c.26.6.77 1.02 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"/></svg>`,
    music: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M9 18V5l12-2v13"/><circle cx="6" cy="18" r="3"/><circle cx="18" cy="16" r="3"/></svg>`,
    search: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"><circle cx="11" cy="11" r="7"/><line x1="20" y1="20" x2="16.2" y2="16.2"/></svg>`,
    ai: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="4" y="8" width="16" height="11" rx="4"/><path d="M12 4v4"/><circle cx="12" cy="3.5" r="1"/><circle cx="9.5" cy="13.5" r="1" fill="currentColor"/><circle cx="14.5" cy="13.5" r="1" fill="currentColor"/></svg>`,
    widgets: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"><rect x="4" y="4" width="6.5" height="6.5" rx="1.5"/><rect x="13.5" y="4" width="6.5" height="6.5" rx="1.5"/><rect x="4" y="13.5" width="6.5" height="6.5" rx="1.5"/><rect x="13.5" y="13.5" width="6.5" height="6.5" rx="1.5"/></svg>`,
    tools: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M14.7 6.3a4 4 0 0 0-5.4 5.4L4 17l3 3 5.3-5.3a4 4 0 0 0 5.4-5.4l-2.5 2.5-2.5-2.5z"/></svg>`,
    controls: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"><line x1="4" y1="6" x2="20" y2="6"/><circle cx="9" cy="6" r="2" fill="#1b1d24"/><line x1="4" y1="12" x2="20" y2="12"/><circle cx="15" cy="12" r="2" fill="#1b1d24"/><line x1="4" y1="18" x2="20" y2="18"/><circle cx="11" cy="18" r="2" fill="#1b1d24"/></svg>`,
    mcp: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M10 13a5 5 0 0 0 7.07 0l2.83-2.83a5 5 0 0 0-7.07-7.07L11 4.93"/><path d="M14 11a5 5 0 0 0-7.07 0L4.1 13.83a5 5 0 0 0 7.07 7.07L13 19.07"/></svg>`,
    close: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><line x1="6" y1="6" x2="18" y2="18"/><line x1="18" y1="6" x2="6" y2="18"/></svg>`,
    prev: `<svg width="20" height="20" viewBox="0 0 24 24" fill="currentColor"><path d="M11 12l9 6V6l-9 6zm-9 0l9 6V6l-9 6z"/></svg>`,
    pause: `<svg width="22" height="22" viewBox="0 0 24 24" fill="currentColor"><rect x="6" y="4" width="4.5" height="16" rx="1.2"/><rect x="13.5" y="4" width="4.5" height="16" rx="1.2"/></svg>`,
    play: `<svg width="22" height="22" viewBox="0 0 24 24" fill="currentColor"><path d="M7 4.5l13 7.5-13 7.5z"/></svg>`,
    next: `<svg width="20" height="20" viewBox="0 0 24 24" fill="currentColor"><path d="M13 12L4 6v12l9-6zm9 0l-9-6v12l9-6z"/></svg>`,
  };

  function makeWavePath(maxX) {
    let d = `M 0 7`;
    const step = 18;
    for (let x = 0; x < maxX; x += step) {
      const x1 = Math.min(x + step / 2, maxX);
      const x2 = Math.min(x + step, maxX);
      const amp = (Math.floor(x / step) % 2 === 0) ? 2 : 12;
      d += ` Q ${x1} ${amp}, ${x2} 7`;
    }
    return d;
  }

  const shell = document.createElement("div");
  shell.className = "fn-notch-shell";
  shell.innerHTML = `
    <div class="fn-notch" id="fnTopNotch" role="region" aria-label="FiNotch live interactive island">
      <button class="fn-closed-bar" id="fnTopToggle" type="button" aria-expanded="false" title="Hover or click to open FiNotch">
        <span class="fn-pip" id="fnPipClosed">${PIP_SVG}</span>
        <span id="fnTopClock">14:03</span>
        <span class="fn-eq" id="fnTopEq"><i></i><i></i><i></i></span>
      </button>

      <div class="fn-body">
        <div class="fn-head">
          <div class="fn-head-left">
            <button class="fn-icon-btn" id="fnGearBtn" type="button" title="Settings (full resizable FiNotchSettings)">${IC.gear}</button>
          </div>

          <div class="fn-tabs" role="tablist" aria-label="FiNotch panels">
            <button class="fn-tab active" data-fntab="music" title="Music" type="button">${IC.music}</button>
            <button class="fn-tab" data-fntab="search" title="Search" type="button">${IC.search}</button>
            <button class="fn-tab" data-fntab="ai" title="AI / Ask FiNotch" type="button">${IC.ai}</button>
            <button class="fn-tab" data-fntab="widgets" title="Widgets" type="button">${IC.widgets}</button>
            <button class="fn-tab" data-fntab="tools" title="Tools" type="button">${IC.tools}</button>
            <button class="fn-tab" data-fntab="controls" title="Quick Controls" type="button">${IC.controls}</button>
            <button class="fn-tab" data-fntab="mcp" title="Local MCP Server" type="button">${IC.mcp}</button>
          </div>

          <div class="fn-head-right">
            <span class="fn-pip" id="fnPipOpen">${PIP_SVG}</span>
            <span id="fnOpenClock">14:03</span>
            <button class="fn-icon-btn" id="fnTopClose" type="button" aria-label="Close notch" style="width:24px;height:24px">${IC.close}</button>
          </div>
        </div>

        <!-- MUSIC (Matches real music.png!) -->
        <div class="fn-pane active" data-fnpane="music">
          <div class="fn-music-top">
            <div class="fn-art"><span class="fn-art-badge">♪</span></div>
            <div class="fn-music-meta">
              <div class="fn-music-title" id="fnTrackTitle">Evening over the hills</div>
              <div class="fn-music-artist" id="fnTrackArtist">The Paper Lanterns</div>
            </div>
            <div class="fn-music-ctrl">
              <div class="fn-transport">
                <button class="fn-tbtn" id="fnPrevBtn" type="button" aria-label="Previous">${IC.prev}</button>
                <button class="fn-tbtn" id="fnPlayBtn" type="button" aria-label="Play or pause">${IC.pause}</button>
                <button class="fn-tbtn" id="fnNextBtn" type="button" aria-label="Next">${IC.next}</button>
              </div>
              <div class="fn-vol-row">
                <span>🔊</span>
                <input id="fnVolSlider" type="range" min="0" max="100" value="68" aria-label="Volume" />
              </div>
            </div>
          </div>

          <div class="fn-squig-wrap">
            <div class="fn-squig-track" id="fnSeekTrack" title="Click to seek">
              <svg class="fn-squig-svg" viewBox="0 0 640 14" preserveAspectRatio="none">
                <line id="fnRestLine" x1="252" y1="7" x2="640" y2="7" stroke="rgba(255,255,255,0.22)" stroke-width="3" stroke-linecap="round"/>
                <path id="fnWavePath" d="${makeWavePath(248)}" fill="none" stroke="#f5f7fa" stroke-width="3" stroke-linecap="round"/>
                <rect id="fnSeekThumb" x="249" y="1" width="4" height="12" rx="2" fill="#f5f7fa"/>
              </svg>
            </div>
            <div class="fn-squig-times"><span id="fnTimeCur">1:23</span><span id="fnTimeLeft">-2:11</span></div>
          </div>

          <div class="fn-lyrics">
            <div class="fn-lyric-now" id="fnLyricNow">And the lights come on below</div>
            <div class="fn-lyric-next" id="fnLyricNext">One by one by one</div>
          </div>
        </div>

        <!-- SEARCH -->
        <div class="fn-pane" data-fnpane="search" style="gap:10px">
          <div class="fn-input-row">
            <input class="fn-input" id="fnSearchInput" type="text" placeholder="Cari file cepat tanpa Bing (164 ms warm)…" autocomplete="off" />
            <button class="fn-chip-sm on" data-drv="all" type="button">All</button>
            <button class="fn-chip-sm" data-drv="C:" type="button">C:</button>
            <button class="fn-chip-sm" data-drv="D:" type="button">D:</button>
            <button class="fn-chip-sm" data-drv="E:" type="button">E:</button>
          </div>
          <div class="fn-ask-reply" id="fnSearchRes" style="font-size:12px"></div>
        </div>

        <!-- AI / ASK FINOTCH (Apps + Ask toggle!) -->
        <div class="fn-pane" data-fnpane="ai">
          <div style="display:flex;align-items:center;justify-content:space-between;margin-bottom:8px">
            <div class="fn-seg" style="margin:0">
              <button class="on" data-aimode="apps" type="button">Apps</button>
              <button data-aimode="ask" type="button">Ask FiNotch</button>
            </div>
            <span style="font-size:11px;color:rgba(245,247,250,0.58)">Ollama · Gemini · OpenRouter · Groq · OpenAI · 9Router (DPAPI)</span>
          </div>
          <div class="fn-ai-grid" id="fnAiApps">
            ${[
              ["ChatGPT", "G", "#ffffff22"], ["Claude", "C", "#e0845640"], ["Gemini", "✦", "#5c9cff40"],
              ["Perplexity", "P", "#22b8cf40"], ["Copilot", "Co", "#7c6cff40"], ["Grok", "X", "#ffffff22"], ["DeepSeek", "D", "#4c6ef540"],
            ].map(([n, g, bg]) => `<button class="fn-ai-tile" type="button" data-aiapp="${n}"><span class="fn-ai-badge" style="background:${bg}">${g}</span><span>${n}</span></button>`).join("")}
          </div>
          <div id="fnAiAsk" style="display:none;flex:1;flex-direction:column;gap:8px;min-height:0">
            <div class="fn-ask-reply" id="fnAskReply">Halo! Aku <b>Pip</b> dari <b>Ask FiNotch</b>. Coba ketik perintah lokal seperti <code>timer 10 menit</code>, <code>volume 40%</code>, <code>sholat</code>, atau tanya tentang <b>9Router / DPAPI</b>.</div>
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
        </div>

        <!-- WIDGETS (Matches real widgets.png 3-card layout!) -->
        <div class="fn-pane" data-fnpane="widgets">
          <div class="fn-wgrid">
            <div class="fn-card">
              <div class="fn-card-title"><span>Surabaya</span><span class="fn-sub">Kemenag RI</span></div>
              <div style="display:flex;align-items:center;justify-content:space-between;margin:6px 0">
                <span class="fn-temp">29°C</span>
                <span style="font-size:32px;line-height:1">⛅</span>
              </div>
              <div class="fn-sub">Next prayer: <b style="color:#fff">Ashar 15:18</b></div>
              <div class="fn-fc-row">
                <div><div class="fn-sub">Mon</div><div>☀️ 32°</div></div>
                <div><div class="fn-sub">Tue</div><div>🌦 28°</div></div>
                <div><div class="fn-sub">Wed</div><div>☁️ 30°</div></div>
              </div>
            </div>
            <div class="fn-card">
              <div class="fn-card-title"><span>Drives &amp; Water</span></div>
              <div>
                <div class="fn-card-title" style="font-size:11.5px"><span>Drive C</span><span class="fn-sub">12 GB free</span></div>
                <div class="fn-drive-bar"><i style="width:86%"></i></div>
              </div>
              <div>
                <div class="fn-card-title" style="font-size:11.5px"><span>Drive E</span><span class="fn-sub">184 GB free</span></div>
                <div class="fn-drive-bar"><i style="width:46%"></i></div>
              </div>
              <div style="display:flex;align-items:center;justify-content:space-between;padding-top:6px;border-top:1px solid rgba(255,255,255,0.09)">
                <span style="font-size:12px;font-weight:700" id="fnWaterTxt">💧 1.0 / 2.0 L</span>
                <button class="fn-btn-w" id="fnWaterBtn" type="button" style="padding:4px 10px;font-size:11px">+250 ml</button>
              </div>
            </div>
            <div class="fn-card">
              <div class="fn-card-title" style="justify-content:center"><span id="fnTimerLbl">Timer</span></div>
              <div class="fn-timer-grid">
                <button class="fn-tchip" data-min="5" type="button">5<small>min</small></button>
                <button class="fn-tchip" data-min="15" type="button">15<small>min</small></button>
                <button class="fn-tchip" data-min="25" type="button">25<small>min</small></button>
                <button class="fn-tchip" data-min="60" type="button">60<small>min</small></button>
              </div>
            </div>
          </div>
        </div>

        <!-- TOOLS -->
        <div class="fn-pane" data-fnpane="tools">
          <div class="fn-tools-grid">
            <button class="fn-tool-card" data-tool="shot" type="button"><span style="font-size:24px">✂️</span><b>Screenshot</b><small>Ctrl + PrtScr</small></button>
            <button class="fn-tool-card" data-tool="ocr" type="button"><span style="font-size:24px">📝</span><b>Offline OCR</b><small>Windows.Media.Ocr</small></button>
            <button class="fn-tool-card" data-tool="hex" type="button"><span style="font-size:24px">🎨</span><b>Color Picker</b><small>HEX / RGB / HSL</small></button>
            <button class="fn-tool-card" data-tool="conv" type="button"><span style="font-size:24px">🔁</span><b>Convert</b><small>PDF / Media / Office</small></button>
          </div>
        </div>

        <!-- QUICK CONTROLS (Sliders icon — no duplicate gear!) -->
        <div class="fn-pane" data-fnpane="controls" style="gap:14px;justify-content:center">
          <div class="fn-ctl-grid">
            <button class="fn-ctl-tile on" data-ctl type="button">Wi-Fi<small>Connected</small></button>
            <button class="fn-ctl-tile on" data-ctl type="button">Bluetooth<small>Ready</small></button>
            <button class="fn-ctl-tile" data-ctl type="button">Night Light<small>Off</small></button>
            <button class="fn-ctl-tile" data-ctl type="button">DND<small>Quiet</small></button>
          </div>
          <div class="fn-card" style="gap:10px">
            <label style="display:grid;grid-template-columns:86px 1fr;align-items:center;font-size:12px"><span>Volume</span><input type="range" min="0" max="100" value="68" style="accent-color:#f5f7fa" /></label>
            <label style="display:grid;grid-template-columns:86px 1fr;align-items:center;font-size:12px"><span>Brightness</span><input type="range" min="10" max="100" value="82" style="accent-color:#f5f7fa" /></label>
          </div>
        </div>

        <!-- MCP -->
        <div class="fn-pane" data-fnpane="mcp">
          <div style="display:flex;gap:12px;flex:1">
            <div class="fn-card" style="flex:1.45">
              <div class="fn-sub">127.0.0.1:47321/mcp · JSON-RPC 2.0</div>
              <pre style="margin:6px 0 0;font-size:11.5px;color:#eef2f7;font-family:Consolas,monospace;white-space:pre-wrap">{"method":"tools/call","params":{"name":"notch_progress","arguments":{"label":"cargo build --release","percent":100}}}</pre>
            </div>
            <div class="fn-card" style="flex:0.8;align-items:center;justify-content:center;gap:10px;text-align:center">
              <div class="fn-sub">8 tools untuk Antigravity, Claude Code &amp; Cursor</div>
              <button class="fn-btn-w" id="fnMcpBtn" type="button">Send Live Toast</button>
            </div>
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

  toggle.addEventListener("click", () => setOpen(true));
  toggle.addEventListener("mouseenter", () => { openTimer = setTimeout(() => setOpen(true), 240); });
  toggle.addEventListener("mouseleave", () => clearTimeout(openTimer));
  closeBtn.addEventListener("click", (e) => { e.stopPropagation(); setOpen(false); });
  document.addEventListener("click", (e) => { if (notch.classList.contains("open") && !notch.contains(e.target)) setOpen(false); });
  document.addEventListener("keydown", (e) => { if (e.key === "Escape") setOpen(false); });

  document.getElementById("fnGearBtn").addEventListener("click", () => {
    flashToast("Opens full resizable FiNotchSettings window (General · Glass White · AI DPAPI · MCP)");
  });

  // Living Pip: blink + cursor tracking + sleepy idle
  setInterval(() => {
    if (pips[0].classList.contains("happy")) return;
    pips.forEach((p) => p.classList.add("blink"));
    setTimeout(() => pips.forEach((p) => p.classList.remove("blink")), 150);
  }, 3800);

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

  // Tab switching
  shell.querySelectorAll(".fn-tab").forEach((btn) => {
    btn.addEventListener("click", () => {
      const k = btn.dataset.fntab;
      shell.querySelectorAll(".fn-tab").forEach((b) => b.classList.toggle("active", b === btn));
      shell.querySelectorAll(".fn-pane").forEach((p) => p.classList.toggle("active", p.dataset.fnpane === k));
      if (k === "search") renderSearch();
    });
  });

  // Music panel interactions (tracks, wavy seek, lyrics)
  const TRACKS = [
    ["Evening over the hills", "The Paper Lanterns", "And the lights come on below", "One by one by one", 214, 83],
    ["Midnight Glass", "FiNotch Sessions", "Quiet tools stay out of your way", "3.50 MB native Rust", 198, 62],
  ];
  let trackIdx = 0, playing = true, curSec = 83;
  function updateMusicUI() {
    const [title, artist, l1, l2, total] = TRACKS[trackIdx];
    const pct = Math.max(0.03, Math.min(0.98, curSec / total));
    const px = Math.round(pct * 640);
    document.getElementById("fnTrackTitle").textContent = title;
    document.getElementById("fnTrackArtist").textContent = artist;
    document.getElementById("fnLyricNow").textContent = l1;
    document.getElementById("fnLyricNext").textContent = l2;
    document.getElementById("fnWavePath").setAttribute("d", makeWavePath(Math.max(6, px - 3)));
    document.getElementById("fnRestLine").setAttribute("x1", String(Math.min(640, px + 4)));
    document.getElementById("fnSeekThumb").setAttribute("x", String(px));
    const fmt = (s) => `${Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}`;
    document.getElementById("fnTimeCur").textContent = fmt(curSec);
    document.getElementById("fnTimeLeft").textContent = `-${fmt(Math.max(0, total - curSec))}`;
  }
  document.getElementById("fnPlayBtn").addEventListener("click", (e) => {
    playing = !playing;
    e.currentTarget.innerHTML = playing ? IC.pause : IC.play;
    document.getElementById("fnTopEq").classList.toggle("paused", !playing);
  });
  document.getElementById("fnPrevBtn").addEventListener("click", () => { trackIdx = (trackIdx + TRACKS.length - 1) % TRACKS.length; curSec = 18; updateMusicUI(); });
  document.getElementById("fnNextBtn").addEventListener("click", () => { trackIdx = (trackIdx + 1) % TRACKS.length; curSec = 12; updateMusicUI(); });
  document.getElementById("fnSeekTrack").addEventListener("click", (e) => {
    const r = e.currentTarget.getBoundingClientRect();
    const frac = Math.max(0, Math.min(1, (e.clientX - r.left) / r.width));
    curSec = Math.round(frac * TRACKS[trackIdx][4]);
    updateMusicUI();
  });
  setInterval(() => {
    if (!playing) return;
    curSec = (curSec + 1) % TRACKS[trackIdx][4];
    updateMusicUI();
  }, 1000);

  // Water & Pomodoro Timer
  let ml = 1000;
  document.getElementById("fnWaterBtn").addEventListener("click", () => {
    ml = ml >= 2000 ? 0 : ml + 250;
    document.getElementById("fnWaterTxt").textContent = `💧 ${(ml / 1000).toFixed(1)} / 2.0 L`;
    makeHappy();
    flashToast(ml === 0 ? "Water counter reset" : `Logged +250 ml · ${(ml / 1000).toFixed(2)} L today`);
  });
  let cdInt = null, cdLeft = 0;
  shell.querySelectorAll("[data-min]").forEach((btn) => {
    btn.addEventListener("click", () => {
      shell.querySelectorAll("[data-min]").forEach((b) => b.classList.remove("active"));
      btn.classList.add("active");
      clearInterval(cdInt);
      cdLeft = Number(btn.dataset.min) * 60;
      const tick = () => {
        const m = Math.floor(cdLeft / 60), s = cdLeft % 60;
        document.getElementById("fnTimerLbl").textContent = `Timer · ${m}:${String(s).padStart(2, "0")}`;
      };
      tick();
      cdInt = setInterval(() => { if (cdLeft > 0) { cdLeft--; tick(); } else clearInterval(cdInt); }, 1000);
      makeHappy(1600);
      flashToast(`Focus timer started: ${btn.dataset.min} min`);
    });
  });

  // AI Apps / Ask toggle
  shell.querySelectorAll("[data-aimode]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const m = btn.dataset.aimode;
      shell.querySelectorAll("[data-aimode]").forEach((b) => b.classList.toggle("on", b === btn));
      document.getElementById("fnAiApps").style.display = m === "apps" ? "grid" : "none";
      document.getElementById("fnAiAsk").style.display = m === "ask" ? "flex" : "none";
      if (m === "ask") document.getElementById("fnAskInput").focus();
    });
  });
  shell.querySelectorAll("[data-aiapp]").forEach((b) => b.addEventListener("click", () => flashToast(`Launches ${b.dataset.aiapp} inside FiNotch AI hub`)));

  const replyEl = document.getElementById("fnAskReply");
  const askInput = document.getElementById("fnAskInput");
  function handleAsk(raw) {
    const q = raw.trim();
    if (!q) return;
    const low = q.toLowerCase();
    let ans = `FiNotch akan meneruskan <b>“${q.replace(/</g, "&lt;")}”</b> ke provider pilihanmu (Ollama, Gemini, OpenRouter, Groq, OpenAI, atau 9Router) dengan kunci terenkripsi <b>Windows DPAPI</b>.`;
    if (low.includes("timer")) ans = "✅ <b>Timer started for 10 min.</b> Berjalan lokal tanpa API key.";
    else if (low.includes("vol")) ans = "🔊 <b>Volume set to 40%.</b> Langsung lewat Windows Core Audio API.";
    else if (low.includes("sholat") || low.includes("salat")) ans = "🕌 <b>Ashar pukul 15:18</b> (38 kota Kemenag RI offline — tanpa internet).";
    else if (low.includes("9router") || low.includes("key")) ans = "🔐 Buka <b>Gerigi kiri atas → AI → AI provider & key</b>. Pilih <b>9Router / Custom</b>, lalu klik <b>Paste key</b> (DPAPI <code>ai_key.json</code>).";
    replyEl.innerHTML = `<div style="color:rgba(220,226,236,.6);margin-bottom:4px">Kamu: ${q.replace(/</g, "&lt;")}</div><div>${ans}</div>`;
    makeHappy(2400);
    askInput.value = "";
  }
  document.getElementById("fnAskForm").addEventListener("submit", (e) => { e.preventDefault(); handleAsk(askInput.value); });
  shell.querySelectorAll("[data-prompt]").forEach((b) => b.addEventListener("click", () => handleAsk(b.dataset.prompt)));

  // Search drive filter demo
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

  // Tools & Controls & MCP
  shell.querySelectorAll("[data-tool]").forEach((b) => b.addEventListener("click", () => {
    const map = { shot: "Screenshot ready (saved & copied)", ocr: 'OCR copied: "FiNotch — 3.50 MB native Rust"', hex: "Color copied: #F5F7FA · rgb(245, 247, 250)", conv: "Local converter ready (PDF / Audio / Video / Office)" };
    makeHappy(1500);
    flashToast(map[b.dataset.tool]);
  }));
  shell.querySelectorAll("[data-ctl]").forEach((b) => b.addEventListener("click", () => b.classList.toggle("on")));
  document.getElementById("fnMcpBtn").addEventListener("click", () => {
    makeHappy(2000);
    flashToast("MCP ✓ cargo build --release · 100% (3.50 MB)");
  });

  // Wire Launch Film "Play with Sound" button cleanly
  const film = document.getElementById("launchFilm");
  const unmuteBtn = document.getElementById("filmUnmuteBtn");
  if (film && unmuteBtn) {
    unmuteBtn.addEventListener("click", () => {
      film.muted = false;
      film.volume = 1.0;
      film.play().catch(() => {});
      unmuteBtn.textContent = "Playing (Sound On)";
    });
    film.addEventListener("pause", () => { unmuteBtn.textContent = "Play with Sound"; });
    film.addEventListener("play", () => { if (!film.muted) unmuteBtn.textContent = "Playing (Sound On)"; });
  }
})();
