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
    calendar: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"><rect x="3.5" y="5" width="17" height="15.5" rx="2.5"/><line x1="3.5" y1="10" x2="20.5" y2="10"/><line x1="8" y1="3" x2="8" y2="6.5"/><line x1="16" y1="3" x2="16" y2="6.5"/></svg>`,
    notes: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M6 3.5h9l3.5 3.5v13.5h-12.5z"/><path d="M14.5 3.5v4h4"/><line x1="9" y1="12" x2="15" y2="12"/><line x1="9" y1="16" x2="13.5" y2="16"/></svg>`,
    widgets: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"><rect x="4" y="4" width="6.5" height="6.5" rx="1.5"/><rect x="13.5" y="4" width="6.5" height="6.5" rx="1.5"/><rect x="4" y="13.5" width="6.5" height="6.5" rx="1.5"/><rect x="13.5" y="13.5" width="6.5" height="6.5" rx="1.5"/></svg>`,
    wallpaper: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"><rect x="3.5" y="4.5" width="17" height="15" rx="2.5"/><circle cx="9" cy="10" r="1.5"/><path d="M4.5 17l5-5 4 4 2.5-2.5 3.5 3.5"/></svg>`,
    tools: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M14.7 6.3a4 4 0 0 0-5.4 5.4L4 17l3 3 5.3-5.3a4 4 0 0 0 5.4-5.4l-2.5 2.5-2.5-2.5z"/></svg>`,
    shelf: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"><rect x="3.5" y="4.5" width="17" height="5" rx="1.5"/><path d="M5 9.5v9a1.5 1.5 0 0 0 1.5 1.5h11a1.5 1.5 0 0 0 1.5-1.5v-9"/><line x1="9.5" y1="13.5" x2="14.5" y2="13.5"/></svg>`,
    taskmgr: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="3.5" y="4.5" width="17" height="15" rx="2.5"/><path d="M6 13h2.5l2-4 2.5 7 2-3h3"/></svg>`,
    screentime: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"><circle cx="12" cy="12" r="8.5"/><path d="M12 7.5v4.5l3 2"/></svg>`,
    clipboard: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"><rect x="5" y="5.5" width="14" height="15" rx="2.2"/><rect x="8.5" y="3" width="7" height="4" rx="1"/></svg>`,
    bell: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M18 8a6 6 0 1 0-12 0c0 7-3 8-3 8h18s-3-1-3-8"/><path d="M13.73 20a2 2 0 0 1-3.46 0"/></svg>`,
    controls: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"><line x1="4" y1="6" x2="20" y2="6"/><circle cx="9" cy="6" r="2" fill="#1b1d24"/><line x1="4" y1="12" x2="20" y2="12"/><circle cx="15" cy="12" r="2" fill="#1b1d24"/><line x1="4" y1="18" x2="20" y2="18"/><circle cx="11" cy="18" r="2" fill="#1b1d24"/></svg>`,
    close: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><line x1="6" y1="6" x2="18" y2="18"/><line x1="18" y1="6" x2="6" y2="18"/></svg>`,
    prev: `<svg width="20" height="20" viewBox="0 0 24 24" fill="currentColor"><path d="M11 12l9 6V6l-9 6zm-9 0l9 6V6l-9 6z"/></svg>`,
    pause: `<svg width="22" height="22" viewBox="0 0 24 24" fill="currentColor"><rect x="6" y="4" width="4.5" height="16" rx="1.2"/><rect x="13.5" y="4" width="4.5" height="16" rx="1.2"/></svg>`,
    play: `<svg width="22" height="22" viewBox="0 0 24 24" fill="currentColor"><path d="M7 4.5l13 7.5-13 7.5z"/></svg>`,
    next: `<svg width="20" height="20" viewBox="0 0 24 24" fill="currentColor"><path d="M13 12L4 6v12l9-6zm9 0l-9-6v12l9-6z"/></svg>`,
    vol: `<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5"/><path d="M15.5 8.5a5 5 0 0 1 0 7"/></svg>`,
    pin: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M12 17v5"/><path d="M9 10.76a2 2 0 0 1-1.11 1.79l-1.78.9A2 2 0 0 0 5 15.24V16h14v-.76a2 2 0 0 0-1.11-1.79l-1.78-.9A2 2 0 0 1 15 10.76V7a1 1 0 0 1 1-1 2 2 0 0 0 0-4H8a2 2 0 0 0 0 4 1 1 0 0 1 1 1z"/></svg>`,
    moon: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M21 12.8A9 9 0 1 1 11.2 3a7 7 0 0 0 9.8 9.8z"/></svg>`,
    drop: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M12 2.7l5.7 6.8a7.4 7.4 0 1 1-11.4 0z"/></svg>`,
    sun: `<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"><circle cx="12" cy="12" r="4"/><path d="M12 2v2m0 16v2M4.9 4.9l1.4 1.4m11.4 11.4l1.4 1.4M2 12h2m16 0h2M4.9 19.1l1.4-1.4m11.4-11.4l1.4-1.4"/></svg>`,
    cloudSun: `<svg width="32" height="32" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><path d="M12 2v2M4.9 4.9l1.4 1.4M2 12h2m14.4-5.7l-1.4 1.4"/><path d="M15.6 10.6a4 4 0 0 0-7.2-1.1"/><path d="M17.5 19H7a4 4 0 0 1-.8-7.9A5.5 5.5 0 0 1 17 10a3.5 3.5 0 0 1 .5 9z"/></svg>`,
    rain: `<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M17.5 15H7a4 4 0 0 1-.8-7.9A5.5 5.5 0 0 1 17 6a3.5 3.5 0 0 1 .5 9z"/><path d="M9 19l-1 2m4-2l-1 2m4-2l-1 2"/></svg>`,
    cloud: `<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"><path d="M17.5 19H7a4 4 0 0 1-.8-7.9A5.5 5.5 0 0 1 17 10a3.5 3.5 0 0 1 .5 9z"/></svg>`,
    crop: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M6 2v14a2 2 0 0 0 2 2h14"/><path d="M18 22V8a2 2 0 0 0-2-2H2"/></svg>`,
    scan: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"><path d="M4 8V5a1 1 0 0 1 1-1h3m8 0h3a1 1 0 0 1 1 1v3m0 8v3a1 1 0 0 1-1 1h-3M8 20H5a1 1 0 0 1-1-1v-3M7 12h10"/></svg>`,
    picker: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M2 22l1-1h3l9-9"/><path d="M3 21v-3l9-9"/><path d="M15 6l3.4-3.4a2.1 2.1 0 1 1 3 3L18 9l.4.4a2.1 2.1 0 1 1-3 3l-3.8-3.8a2.1 2.1 0 1 1 3-3z"/></svg>`,
    convert: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M17 2l4 4-4 4"/><path d="M3 11v-1a4 4 0 0 1 4-4h14"/><path d="M7 22l-4-4 4-4"/><path d="M21 13v1a4 4 0 0 1-4 4H3"/></svg>`,
    file: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"><path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/><polyline points="14 2 14 8 20 8"/></svg>`,
    box: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"><path d="M21 16V8a2 2 0 0 0-1-1.73l-7-4a2 2 0 0 0-2 0l-7 4A2 2 0 0 0 3 8v8a2 2 0 0 0 1 1.73l7 4a2 2 0 0 0 2 0l7-4A2 2 0 0 0 21 16z"/><polyline points="3.3 7 12 12 20.7 7"/><line x1="12" y1="22" x2="12" y2="12"/></svg>`,
    cpu: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"><rect x="4" y="4" width="16" height="16" rx="2"/><rect x="9" y="9" width="6" height="6"/><path d="M9 1v3m6-3v3M9 20v3m6-3v3M20 9h3m-3 5h3M1 9h3m-3 5h3"/></svg>`,
    globe: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"><circle cx="12" cy="12" r="10"/><line x1="2" y1="12" x2="22" y2="12"/><path d="M12 2a15.3 15.3 0 0 1 4 10 15.3 15.3 0 0 1-4 10 15.3 15.3 0 0 1-4-10 15.3 15.3 0 0 1 4-10z"/></svg>`,
    code: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><polyline points="16 18 22 12 16 6"/><polyline points="8 6 2 12 8 18"/></svg>`,
    lock: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"><rect x="4" y="11" width="16" height="10" rx="2"/><path d="M8 11V7a4 4 0 0 1 8 0v4"/></svg>`,
    img: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"><rect x="3" y="3" width="18" height="18" rx="2"/><circle cx="8.5" cy="8.5" r="1.5"/><path d="M21 15l-5-5L5 21"/></svg>`,
    zap: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"><polygon points="13 2 3 14 12 14 11 22 21 10 12 10 13 2"/></svg>`,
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

  const TABS = [
    ["music", "Music"], ["search", "Search"], ["ai", "AI / Ask"], ["widgets", "Widgets"],
    ["calendar", "Calendar"], ["notes", "Notes"], ["screentime", "Screen Time"], ["tools", "Tools"],
    ["shelf", "Shelf"], ["clipboard", "Clipboard"], ["taskmgr", "TaskMgr"], ["bell", "Notifications"],
    ["controls", "Controls"], ["wallpaper", "Wallpapers"],
  ];

  const shell = document.createElement("div");
  shell.className = "fn-notch-shell";
  shell.innerHTML = `
    <div class="fn-notch" id="fnTopNotch" role="region" aria-label="FiNotch live interactive island">
      <button class="fn-closed-bar" id="fnTopToggle" type="button" aria-expanded="false" title="Hover or click to open all 14 FiNotch panels">
        <span class="fn-pip" id="fnPipClosed">${PIP_SVG}</span>
        <span id="fnTopClock">14:24</span>
        <span class="fn-eq" id="fnTopEq"><i></i><i></i><i></i></span>
      </button>

      <div class="fn-body">
        <div class="fn-head">
          <div class="fn-head-left">
            <button class="fn-icon-btn" id="fnGearBtn" type="button" title="Settings (full resizable FiNotchSettings)">${IC.gear}</button>
          </div>
          <div class="fn-tabs" role="tablist" aria-label="All 14 FiNotch panels">
            ${TABS.map(([k, t], i) => `<button class="fn-tab${i === 0 ? " active" : ""}" data-fntab="${k}" title="${t}" type="button">${IC[k]}</button>`).join("")}
          </div>
          <div class="fn-head-right">
            <span class="fn-pip" id="fnPipOpen">${PIP_SVG}</span>
            <span id="fnOpenClock">14:24</span>
            <button class="fn-icon-btn" id="fnTopClose" type="button" aria-label="Close notch" style="width:24px;height:24px">${IC.close}</button>
          </div>
        </div>

        <!-- 1. MUSIC -->
        <div class="fn-pane active" data-fnpane="music">
          <div class="fn-music-top">
            <div class="fn-art"><span class="fn-art-badge">♪</span></div>
            <div class="fn-music-meta">
              <div class="fn-music-title" id="fnTrackTitle">Evening over the hills</div>
              <div class="fn-music-artist" id="fnTrackArtist">The Paper Lanterns</div>
            </div>
            <div class="fn-music-ctrl">
              <div class="fn-transport">
                <button class="fn-tbtn" id="fnPrevBtn" type="button">${IC.prev}</button>
                <button class="fn-tbtn" id="fnPlayBtn" type="button">${IC.pause}</button>
                <button class="fn-tbtn" id="fnNextBtn" type="button">${IC.next}</button>
              </div>
              <div class="fn-vol-row">${IC.vol}<input id="fnVolSlider" type="range" min="0" max="100" value="68" /></div>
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

        <!-- 2. SEARCH -->
        <div class="fn-pane" data-fnpane="search" style="gap:10px">
          <div class="fn-input-row">
            <input class="fn-input" id="fnSearchInput" type="text" placeholder="Cari file / ketik 120*4 = (164 ms warm, zero Bing)…" autocomplete="off" />
            <button class="fn-chip-sm on" data-drv="all" type="button">All</button>
            <button class="fn-chip-sm" data-drv="C:" type="button">C:</button>
            <button class="fn-chip-sm" data-drv="D:" type="button">D:</button>
            <button class="fn-chip-sm" data-drv="E:" type="button">E:</button>
          </div>
          <div class="fn-ask-reply" id="fnSearchRes" style="font-size:12px"></div>
        </div>

        <!-- 3. AI / ASK FINOTCH -->
        <div class="fn-pane" data-fnpane="ai">
          <div style="display:flex;align-items:center;justify-content:space-between;margin-bottom:8px;gap:8px;flex-wrap:wrap">
            <div class="fn-seg" style="margin:0"><button class="on" data-aimode="apps" type="button">Apps</button><button data-aimode="ask" type="button">Ask FiNotch</button><button data-aimode="mcp" type="button">MCP Bridge</button></div>
            <span style="font-size:11px;color:rgba(245,247,250,0.58)">Gemini (default) · 9Router · OpenRouter · Groq · OpenAI · Ollama</span>
          </div>
          <div class="fn-ai-grid" id="fnAiApps">
            ${[["ChatGPT","chatgpt"],["Claude","claude"],["Gemini","gemini"],["Perplexity","perplexity"],["Copilot","copilot"],["Grok","grok"],["DeepSeek","deepseek"],
              ["Meta AI","metaai"],["Mistral","mistral"],["Qwen","qwen"],["Kimi","kimi"],["NotebookLM","notebooklm"],["Poe","poe"],["Hugging","huggingface"]]
              .map(([n,slug])=>`<button class="fn-ai-tile" type="button" data-aiapp="${n}"><span class="fn-ai-badge"><img src="assets/brands/${slug}.svg" alt="${n}" width="26" height="26" loading="lazy" decoding="async" /></span><span>${n}</span></button>`).join("")}
          </div>
          <div id="fnAiAsk" style="display:none;flex:1;flex-direction:column;gap:8px;min-height:0">
            <div class="fn-ask-reply" id="fnAskReply">Halo! Aku <b>Pip</b> dari <b>Ask FiNotch</b>. Ketik perintah lokal seperti <code>timer 10 menit</code>, <code>sholat</code>, <code>volume 40%</code>, atau tanya <b>9Router / DPAPI</b>.</div>
            <div style="display:flex;gap:5px;flex-wrap:wrap">
              <button class="fn-chip-sm" data-prompt="timer 10 menit" type="button">timer 10 menit</button>
              <button class="fn-chip-sm" data-prompt="sholat" type="button">sholat</button>
              <button class="fn-chip-sm" data-prompt="volume 40%" type="button">volume 40%</button>
              <button class="fn-chip-sm" data-prompt="9router" type="button">9Router / DPAPI</button>
            </div>
            <form class="fn-input-row" id="fnAskForm"><input class="fn-input" id="fnAskInput" type="text" placeholder="Tanya FiNotch atau ketik perintah…" autocomplete="off" /><button class="fn-btn-w" type="submit">Kirim</button></form>
          </div>
          <div id="fnAiMcp" class="fn-mcp-wrap" style="display:none">
            <div class="fn-card" style="flex:1.45"><div class="fn-sub">127.0.0.1:47321/mcp · JSON-RPC 2.0</div><pre style="margin:6px 0 0;font-size:11.5px;color:#eef2f7;font-family:Consolas,monospace;white-space:pre-wrap">{"method":"tools/call","params":{"name":"notch_progress","arguments":{"label":"cargo build --release","percent":100}}}</pre></div>
            <div class="fn-card" style="flex:0.8;align-items:center;justify-content:center;gap:10px;text-align:center"><div class="fn-sub">8 tools untuk Antigravity, Claude Code &amp; Cursor</div><button class="fn-btn-w" id="fnMcpBtn" type="button">Send Live Toast</button></div>
          </div>
        </div>

        <!-- 4. CALENDAR -->
        <div class="fn-pane" data-fnpane="calendar">
          <div class="fn-cal-grid">
            <div class="fn-card">
              <div class="fn-card-title"><span>December 2026</span><span class="fn-sub">.ics Sync</span></div>
              <div class="fn-cal-days">
                ${["M","T","W","T","F","S","S"].map(d=>`<span class="hd">${d}</span>`).join("")}
                ${Array.from({length:28},(_,i)=>`<span class="${i+1===27?"today":""}">${i+1}</span>`).join("")}
              </div>
            </div>
            <div class="fn-card">
              <div class="fn-card-title"><span>Upcoming &amp; Reminders</span><span class="fn-sub">Read-only</span></div>
              <div class="fn-row-list">
                <div class="fn-row-item"><span class="fn-ri">${IC.pin} Ship FiNotch v2.8.0</span><span class="fn-sub">14:30</span></div>
                <div class="fn-row-item"><span class="fn-ri">${IC.moon} Ashar (Kemenag RI)</span><span class="fn-sub">15:18</span></div>
                <div class="fn-row-item"><span class="fn-ri">${IC.drop} Drink water reminder</span><span class="fn-sub">16:00</span></div>
              </div>
              <div class="fn-sub">No OAuth required · paste any Google/Outlook <code>.ics</code> URL.</div>
            </div>
          </div>
        </div>

        <!-- 5. NOTES & TODO -->
        <div class="fn-pane" data-fnpane="notes" style="display:none;gap:10px">
          <div class="fn-notes-grid">
            <textarea class="fn-note-area" placeholder="Scratchpad tersimpan lokal di PC kamu…">• FiNotch v2.8.0: 3.78 MB Rust · 1,345 tests
• Gemini default + per-key test + AI stats
• 8-category Cleaner &amp; Battery/SSD Health</textarea>
            <div class="fn-card">
              <div class="fn-card-title"><span>To-Do</span><span class="fn-sub">Local</span></div>
              <div class="fn-row-list" id="fnTodoList">
                <label class="fn-row-item" style="cursor:pointer"><span><input type="checkbox" checked /> Ship 1080p sound MP4</span></label>
                <label class="fn-row-item" style="cursor:pointer"><span><input type="checkbox" checked /> 14-panel auto-slider</span></label>
                <label class="fn-row-item" style="cursor:pointer"><span><input type="checkbox" /> Desktop Glass Widgets</span></label>
              </div>
            </div>
          </div>
        </div>

        <!-- 6. WIDGETS -->
        <div class="fn-pane" data-fnpane="widgets">
          <div class="fn-wgrid">
            <div class="fn-card">
              <div class="fn-card-title"><span>Surabaya</span><span class="fn-sub">38 Cities ID</span></div>
              <div style="display:flex;align-items:center;justify-content:space-between;margin:6px 0"><span class="fn-temp">29°C</span><span style="opacity:.9">${IC.cloudSun}</span></div>
              <div class="fn-sub">Next prayer: <b style="color:#fff">Ashar 15:18</b></div>
              <div class="fn-fc-row"><div><div class="fn-sub">Mon</div><div class="fn-ri" style="margin-top:3px">${IC.sun}32°</div></div><div><div class="fn-sub">Tue</div><div class="fn-ri" style="margin-top:3px">${IC.rain}28°</div></div><div><div class="fn-sub">Wed</div><div class="fn-ri" style="margin-top:3px">${IC.cloud}30°</div></div></div>
            </div>
            <div class="fn-card">
              <div class="fn-card-title"><span>Drives &amp; Water</span></div>
              <div><div class="fn-card-title" style="font-size:11.5px"><span>Drive C</span><span class="fn-sub">12 GB free</span></div><div class="fn-drive-bar"><i style="width:86%"></i></div></div>
              <div><div class="fn-card-title" style="font-size:11.5px"><span>Drive E</span><span class="fn-sub">184 GB free</span></div><div class="fn-drive-bar"><i style="width:46%"></i></div></div>
              <div style="display:flex;align-items:center;justify-content:space-between;padding-top:6px;border-top:1px solid rgba(255,255,255,0.09)">
                <span class="fn-ri" style="font-size:12px;font-weight:700" id="fnWaterTxt">${IC.drop} 1.0 / 2.0 L</span>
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

        <!-- 7. WALLPAPERS -->
        <div class="fn-pane" data-fnpane="wallpaper">
          <div class="fn-wall-grid">
            <button class="fn-wall-swatch on" data-wall="linear-gradient(135deg,#22252d,#0e1015)" style="background:linear-gradient(135deg,#333845,#101218)" type="button">Glass White</button>
            <button class="fn-wall-swatch" data-wall="linear-gradient(135deg,#3d2f52,#191326)" style="background:linear-gradient(135deg,#6f4c7e,#281c3a)" type="button">Dusk Violet</button>
            <button class="fn-wall-swatch" data-wall="linear-gradient(135deg,#1d3640,#0f181c)" style="background:linear-gradient(135deg,#2c5364,#0f2027)" type="button">Deep Slate</button>
            <button class="fn-wall-swatch" data-wall="linear-gradient(135deg,#3d2e28,#1a1412)" style="background:linear-gradient(135deg,#6b4e3d,#241914)" type="button">Warm Bronze</button>
          </div>
        </div>

        <!-- 8. TOOLS -->
        <div class="fn-pane" data-fnpane="tools">
          <div class="fn-tools-grid">
            <button class="fn-tool-card" data-tool="shot" type="button">${IC.crop}<b>Screenshot</b><small>Ctrl + PrtScr</small></button>
            <button class="fn-tool-card" data-tool="ocr" type="button">${IC.scan}<b>Offline OCR</b><small>Windows.Media.Ocr</small></button>
            <button class="fn-tool-card" data-tool="hex" type="button">${IC.picker}<b>Color Picker</b><small>HEX / RGB / HSL</small></button>
            <button class="fn-tool-card" data-tool="conv" type="button">${IC.convert}<b>Convert</b><small>PDF / Media / Office</small></button>
          </div>
        </div>

        <!-- 9. FILE SHELF -->
        <div class="fn-pane" data-fnpane="shelf" style="gap:10px">
          <div class="fn-row-list" id="fnShelfList">
            <div class="fn-row-item"><span class="fn-ri">${IC.file} proposal-skripsi.pdf</span><span class="fn-sub">2.4 MB · Drag or Copy</span></div>
            <div class="fn-row-item"><span class="fn-ri">${IC.box} finotch.exe</span><span class="fn-sub">3.50 MB · Pure Rust</span></div>
          </div>
          <div style="display:flex;gap:8px;margin-top:auto">
            <button class="fn-btn-w" id="fnShelfAdd" type="button">+ Stage sample file</button>
            <button class="fn-chip-sm" id="fnShelfClear" type="button">Clear shelf</button>
          </div>
        </div>

        <!-- 10. TASK MANAGER (+ NPU & Wi-Fi) -->
        <div class="fn-pane" data-fnpane="taskmgr" style="gap:10px">
          <div class="fn-tm-sparks">
            ${[["CPU","19%"],["RAM","44%"],["GPU","12%"],["NPU","0%"],["Wi-Fi","2.4M"]].map(([k,v])=>`<div class="fn-tm-box"><small><span>${k}</span><b style="color:#fff" data-tm="${k}">${v}</b></small><svg viewBox="0 0 80 22" style="width:100%;height:22px"><polyline data-tms="${k}" fill="none" stroke="#f5f7fa" stroke-width="1.8" points="0,18 14,12 28,15 44,7 58,13 70,9 80,11"/></svg></div>`).join("")}
          </div>
          <div class="fn-row-list">
            <div class="fn-row-item"><span class="fn-ri">${IC.cpu} finotch.exe</span><span class="fn-sub">0.1% CPU · 21.1 MB WS</span></div>
            <div class="fn-row-item"><span class="fn-ri">${IC.globe} chrome.exe</span><span class="fn-sub">4.8% CPU · 1.2 GB</span></div>
            <div class="fn-row-item"><span class="fn-ri">${IC.code} Code.exe</span><span class="fn-sub">2.1% CPU · 540 MB</span></div>
          </div>
        </div>

        <!-- 11. SCREEN TIME -->
        <div class="fn-pane" data-fnpane="screentime" style="gap:10px;justify-content:center">
          <div class="fn-card" style="gap:10px">
            <div class="fn-card-title"><span>Today · 100% Local (14-day history)</span><span class="fn-sub">5h 12m</span></div>
            <div class="fn-st-bar"><span>VS Code</span><i><b style="width:82%"></b></i><span class="fn-sub">2h 40m</span></div>
            <div class="fn-st-bar"><span>Chrome</span><i><b style="width:52%"></b></i><span class="fn-sub">1h 32m</span></div>
            <div class="fn-st-bar"><span>Terminal</span><i><b style="width:30%"></b></i><span class="fn-sub">48m</span></div>
            <div class="fn-st-bar"><span>Explorer</span><i><b style="width:12%"></b></i><span class="fn-sub">12m</span></div>
          </div>
        </div>

        <!-- 12. CLIPBOARD (DPAPI) -->
        <div class="fn-pane" data-fnpane="clipboard" style="gap:8px">
          <div class="fn-row-list">
            ${["cargo build --release","http://127.0.0.1:47321/mcp","#F5F7FA · Transparent Glass White","https://itzluthfi.github.io/FiNotch/"]
              .map(t=>`<button class="fn-row-item" data-clip="${t}" type="button" style="border:none;color:#f5f7fa;cursor:pointer;text-align:left"><span style="font-family:Consolas,monospace;font-size:11.5px">${t}</span><span class="fn-sub">Copy</span></button>`).join("")}
          </div>
          <div class="fn-sub fn-ri">${IC.lock} Encrypted with Windows DPAPI · skips password managers automatically.</div>
        </div>

        <!-- 13. NOTIFICATIONS -->
        <div class="fn-pane" data-fnpane="bell" style="gap:8px">
          <div class="fn-row-list">
            <div class="fn-row-item"><span><b>GitHub Actions</b> · Release v1.2.0 succeeded</span><span class="fn-sub">2m</span></div>
            <div class="fn-row-item"><span><b>FiNotch</b> · Working Set trimmed to 20.2 MB</span><span class="fn-sub">5m</span></div>
            <div class="fn-row-item"><span><b>Prayer Reminder</b> · Ashar in 54 min</span><span class="fn-sub">14:24</span></div>
          </div>
        </div>

        <!-- 14. QUICK CONTROLS -->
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
  document.getElementById("fnGearBtn").addEventListener("click", () => flashToast("Opens full resizable FiNotchSettings window (General · Glass White · AI DPAPI · MCP)"));

  // Idle-safe intervals: zero churn when tab is hidden or notch is closed
  setInterval(() => {
    if (document.hidden || pips[0].classList.contains("happy")) return;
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

  function tickClock() {
    const t = new Date().toLocaleTimeString([], { hour: "2-digit", minute: "2-digit", hour12: false });
    document.getElementById("fnTopClock").textContent = t;
    document.getElementById("fnOpenClock").textContent = t;
  }
  tickClock(); setInterval(tickClock, 15000);

  // Switch among all 14 tabs
  shell.querySelectorAll(".fn-tab").forEach((btn) => {
    btn.addEventListener("click", () => {
      const k = btn.dataset.fntab;
      shell.querySelectorAll(".fn-tab").forEach((b) => b.classList.toggle("active", b === btn));
      shell.querySelectorAll(".fn-pane").forEach((p) => {
        const on = p.dataset.fnpane === k;
        p.classList.toggle("active", on);
        p.style.display = on ? "flex" : "none";
      });
      if (k === "search") renderSearch();
    });
  });

  // Music controls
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
  document.getElementById("fnPlayBtn").addEventListener("click", (e) => { playing = !playing; e.currentTarget.innerHTML = playing ? IC.pause : IC.play; document.getElementById("fnTopEq").classList.toggle("paused", !playing); });
  document.getElementById("fnPrevBtn").addEventListener("click", () => { trackIdx = (trackIdx + TRACKS.length - 1) % TRACKS.length; curSec = 18; updateMusicUI(); });
  document.getElementById("fnNextBtn").addEventListener("click", () => { trackIdx = (trackIdx + 1) % TRACKS.length; curSec = 12; updateMusicUI(); });
  document.getElementById("fnSeekTrack").addEventListener("click", (e) => { const r = e.currentTarget.getBoundingClientRect(); curSec = Math.round(Math.max(0, Math.min(1, (e.clientX - r.left) / r.width)) * TRACKS[trackIdx][4]); updateMusicUI(); });
  setInterval(() => { if (!playing || document.hidden || !notch.classList.contains("open")) return; curSec = (curSec + 1) % TRACKS[trackIdx][4]; updateMusicUI(); }, 1000);

  // Search + quick calc
  const SAMPLE_FILES = [["C:","README.md","C:\\Users\\luthf\\Documents"],["D:","proposal-final.pdf","D:\\Kuliah\\Skripsi"],["E:","finotch.exe","E:\\FiNotch\\dist"],["E:","render_trailer_v3.py","E:\\FiNotch\\scripts"],["E:","finotch-showcase-v3.mp4","E:\\FiNotch\\dist"],["D:","design-notes.docx","D:\\Work"]];
  let curDrv = "all";
  function renderSearch() {
    const raw = (document.getElementById("fnSearchInput").value || "").trim();
    const res = document.getElementById("fnSearchRes");
    if (/^[0-9+\-*/().\s]+=$/.test(raw)) {
      try { const v = Function(`"use strict";return (${raw.slice(0,-1)})`)(); res.innerHTML = `<div style="font-size:20px;font-weight:800">= ${v}</div><div class="fn-sub">Instant local math calculator</div>`; return; } catch {}
    }
    const q = raw.toLowerCase();
    const list = SAMPLE_FILES.filter(([d, n]) => (curDrv === "all" || d === curDrv) && (!q || n.toLowerCase().includes(q)));
    res.innerHTML = list.length
      ? list.map(([d, n, p]) => `<div style="display:flex;justify-content:space-between;padding:4px 0;border-bottom:1px solid rgba(255,255,255,.06)"><span><b>${n}</b></span><span style="color:rgba(220,226,236,.55)">${p}</span></div>`).join("") + `<div class="fn-ri" style="margin-top:6px;font-size:11px;color:rgba(220,226,236,.6)">${IC.zap} Measured warm SystemIndex COM: <b>164 ms</b> for 40 files · zero Bing/WebView</div>`
      : `<div style="color:rgba(220,226,236,.55)">No matches on ${curDrv}.</div>`;
  }
  document.getElementById("fnSearchInput").addEventListener("input", renderSearch);
  shell.querySelectorAll("[data-drv]").forEach((b) => b.addEventListener("click", () => { curDrv = b.dataset.drv; shell.querySelectorAll("[data-drv]").forEach((x) => x.classList.toggle("on", x === b)); renderSearch(); }));

  // AI Apps / Ask / MCP
  shell.querySelectorAll("[data-aimode]").forEach((btn) => btn.addEventListener("click", () => {
    const m = btn.dataset.aimode;
    shell.querySelectorAll("[data-aimode]").forEach((b) => b.classList.toggle("on", b === btn));
    document.getElementById("fnAiApps").style.display = m === "apps" ? "grid" : "none";
    document.getElementById("fnAiAsk").style.display = m === "ask" ? "flex" : "none";
    document.getElementById("fnAiMcp").style.display = m === "mcp" ? "flex" : "none";
    if (m === "ask") document.getElementById("fnAskInput").focus();
  }));
  shell.querySelectorAll("[data-aiapp]").forEach((b) => b.addEventListener("click", () => flashToast(`Launches ${b.dataset.aiapp} inside FiNotch AI hub`)));
  function handleAsk(raw) {
    const q = raw.trim(); if (!q) return;
    const low = q.toLowerCase();
    let ans = `FiNotch meneruskan <b>“${q.replace(/</g,"&lt;")}”</b> ke provider pilihanmu (Ollama, Gemini, OpenRouter, Groq, OpenAI, atau 9Router) dengan kunci terenkripsi <b>Windows DPAPI</b>.`;
    if (low.includes("timer")) ans = "<b>Timer started for 10 min.</b> Lokal tanpa API key.";
    else if (low.includes("vol")) ans = "<b>Volume set to 40%.</b> Windows Core Audio API.";
    else if (low.includes("sholat") || low.includes("salat")) ans = "<b>Ashar pukul 15:18</b> (38 kota Kemenag RI offline).";
    else if (low.includes("9router") || low.includes("key")) ans = "Buka <b>Gerigi kiri atas → AI → AI provider & key</b> → pilih <b>9Router / Custom</b> → <b>Paste key</b> (DPAPI).";
    document.getElementById("fnAskReply").innerHTML = `<div style="color:rgba(220,226,236,.6);margin-bottom:4px">Kamu: ${q.replace(/</g,"&lt;")}</div><div>${ans}</div>`;
    makeHappy(2400); document.getElementById("fnAskInput").value = "";
  }
  document.getElementById("fnAskForm").addEventListener("submit", (e) => { e.preventDefault(); handleAsk(document.getElementById("fnAskInput").value); });
  shell.querySelectorAll("[data-prompt]").forEach((b) => b.addEventListener("click", () => handleAsk(b.dataset.prompt)));
  document.getElementById("fnMcpBtn").addEventListener("click", () => { makeHappy(2000); flashToast("MCP ✓ cargo build --release · 100% (3.78 MB)"); });

  // Water & Timer
  let ml = 1000;
  document.getElementById("fnWaterBtn").addEventListener("click", () => {
    ml = ml >= 2000 ? 0 : ml + 250;
    document.getElementById("fnWaterTxt").innerHTML = `${IC.drop} ${(ml / 1000).toFixed(1)} / 2.0 L`;
    makeHappy(); flashToast(ml === 0 ? "Water counter reset" : `Logged +250 ml · ${(ml / 1000).toFixed(2)} L today`);
  });
  let cdInt = null, cdLeft = 0;
  shell.querySelectorAll("[data-min]").forEach((btn) => btn.addEventListener("click", () => {
    shell.querySelectorAll("[data-min]").forEach((b) => b.classList.remove("active"));
    btn.classList.add("active"); clearInterval(cdInt); cdLeft = Number(btn.dataset.min) * 60;
    const tick = () => { document.getElementById("fnTimerLbl").textContent = `Timer · ${Math.floor(cdLeft/60)}:${String(cdLeft%60).padStart(2,"0")}`; };
    tick(); cdInt = setInterval(() => { if (cdLeft > 0) { cdLeft--; tick(); } else clearInterval(cdInt); }, 1000);
    makeHappy(1600); flashToast(`Focus timer started: ${btn.dataset.min} min`);
  }));

  // Wallpapers / Tools / Shelf / Clipboard / Controls
  shell.querySelectorAll("[data-wall]").forEach((b) => b.addEventListener("click", () => {
    shell.querySelectorAll("[data-wall]").forEach((x) => x.classList.toggle("on", x === b));
    notch.style.background = b.dataset.wall;
    flashToast(`Preview theme: ${b.textContent}`);
  }));
  shell.querySelectorAll("[data-tool]").forEach((b) => b.addEventListener("click", () => {
    const map = { shot:"Screenshot ready (saved & copied)", ocr:'OCR copied: "FiNotch — 3.50 MB native Rust"', hex:"Color copied: #F5F7FA · rgb(245, 247, 250)", conv:"Local converter ready (PDF / Audio / Video / Office)" };
    makeHappy(1500); flashToast(map[b.dataset.tool]);
  }));
  document.getElementById("fnShelfAdd").addEventListener("click", () => {
    const row = document.createElement("div"); row.className = "fn-row-item";
    row.innerHTML = `<span class="fn-ri">${IC.img} preview-capture.png</span><span class="fn-sub">0.4 MB · Staged</span>`;
    document.getElementById("fnShelfList").appendChild(row); makeHappy(1200);
  });
  document.getElementById("fnShelfClear").addEventListener("click", () => { document.getElementById("fnShelfList").innerHTML = `<div class="fn-sub">Shelf empty — drop files anytime.</div>`; });
  shell.querySelectorAll("[data-clip]").forEach((b) => b.addEventListener("click", async () => { try { await navigator.clipboard.writeText(b.dataset.clip); } catch {} flashToast(`Copied: ${b.dataset.clip}`); }));
  shell.querySelectorAll("[data-ctl]").forEach((b) => b.addEventListener("click", () => b.classList.toggle("on")));

  // Wire Launch Film sound toggle ("Unmute Sound" / "Mute")
  const film = document.getElementById("launchFilm"), unmuteBtn = document.getElementById("filmUnmuteBtn");
  if (film && unmuteBtn) {
    unmuteBtn.addEventListener("click", () => {
      if (film.paused) {
        film.muted = false;
        film.volume = 1.0;
        film.play().catch(() => {});
        unmuteBtn.textContent = "Mute Sound";
      } else {
        film.muted = !film.muted;
        unmuteBtn.textContent = film.muted ? "Unmute Sound" : "Mute Sound";
      }
    });
    film.addEventListener("volumechange", () => {
      unmuteBtn.textContent = film.muted ? "Unmute Sound" : "Mute Sound";
    });
    film.addEventListener("pause", () => { unmuteBtn.textContent = "Play with Sound"; });
    film.addEventListener("play", () => { unmuteBtn.textContent = film.muted ? "Unmute Sound" : "Mute Sound"; });
  }
})();
